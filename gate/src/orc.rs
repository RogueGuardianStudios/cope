//! The side of the Gate the Orc sees. The agent host starts the Gate as the Orc's tool server when the user
//! runs /cope, and the Gate lives exactly as long as that session. It reads one JSON message a line on its
//! standard input and writes one a line on its standard output.

use crate::names::{kinds, senders};
use crate::dispatch::{self, Ask};
use crate::gate::{strings, Shared};
use crate::ledger::{Ledger, Query};
use crate::{cards, land, ledger, mapchange, plan};
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};

fn tool(name: &str, does: &str, props: Value, required: &[&str]) -> Value {
    json!({ "name": name, "description": does, "inputSchema": { "type": "object", "properties": props, "required": required } })
}

fn tools() -> Vec<Value> {
    let s = json!({ "type": "string" });
    vec![
        tool("set_up", "Set this folder up as a COPE project. Only in a folder that is not one yet. A new project is set up once the user has said what it is for. A folder that already holds code may be set up to have what is there mapped, before anyone says what it is for: then leave the goal out. It writes the project's settings from COPE's defaults and gives it an empty map.", json!({ "goal": { "type": "string", "description": "What the project is for and what done looks like, in the user's own words, unchanged. Left out where the folder already holds code and the user has not said" } }), &[]),
        tool("correct_folder", "Pass on the user's words saying the Gate found the wrong one of the three at its start. Only in a folder that is not set up, and only between the two such a folder can be: a folder that is set up cannot be corrected into one that is not. The Gate then goes on as the user said: a new project is set up with its goal, and code may be set up with none. The Gate writes nothing in a folder that is not set up, so a correction holds for this sitting only until the folder is set up, and is written to the record then. If the sitting ends first it is not kept.", json!({
            "users_words": { "type": "string", "description": "What the user said that says the Gate found the wrong one, unchanged" },
            "folder_is": { "type": "string", "description": "What the user says the folder is instead, in exactly these words: a new project, or code that is not yet a COPE project" },
        }), &["users_words", "folder_is"]),
        tool("where_am_i", "Call this first, and whenever you are unsure. Returns the project, its goal, the Runners and their state, and your inbox: what has happened that needs attention. It names the chart that is not finished, with its destination.", json!({}), &[]),
        tool("start_runner", "Ask the Gate to start a Runner in a role from the Runner PlayBook. It returns at once with the session's name; use wait_for to learn how it ended.", json!({
            "role": { "type": "string", "description": "builder, checker, reviewer, spec-writer, slicer or finder" },
            "ticket": { "type": "string", "description": "The ticket's name, for a role that needs one" },
            "question": { "type": "string", "description": "For a role that needs one: the question or request, in the user's words where it came from them" },
            "worktree_of": { "type": "string", "description": "For a checker: the session whose work it checks" },
            "one_tier_up": { "type": "boolean", "description": "For a fresh builder after the fix rounds are used up: one tier above the role's own" },
            "pointers": { "type": "array", "items": { "type": "string" }, "description": "Cards of the map the Runner may read, such as /gate/guard.md. It may also read any card those link to" },
        }), &["role"]),
        tool("start_step", "Put a task through an agent pattern of the PlayBook, such as build. The Gate then starts each Runner the pattern calls for, in turn, and moves the work on by what each returns. You start the step and wait for it; you do not start its Runners yourself.", json!({
            "pattern": { "type": "string", "description": "The pattern's name, such as build" },
            "ticket": { "type": "string", "description": "The ticket, where the pattern is for one" },
            "question": { "type": "string", "description": "The question, where the pattern is for one" },
            "notes": { "type": "object", "description": "What you add for a slot, beside its task, by the slot's name. It adds to the task and never replaces it" },
            "pointers": { "type": "array", "items": { "type": "string" }, "description": "Cards every Runner of the step is pointed to, such as the spec" },
        }), &["pattern"]),
        tool("wait_for_step", "Wait until a step has ended, or waits for the user's word, then return the outcome it ended in, and why. A step one of whose Runners could not start, or a check of whose ticket could not start, stands on the words 'could not start' with the cause, and waits, with the words it can be given back: tell the user the cause in plain words, and give the step their word with answer_step. It also comes back while the step goes on when a Runner of it is at its research limit, with what wait_for gives at that limit for each such Runner under at_the_research_limit.", json!({ "step": s }), &["step"]),
        tool("answer_step", "Give a step that waits for the user's word that word, with the user's own words, which the record keeps. To a step whose Runner could not start the user says one of two things: start it again, which starts that same slot afresh once the cause is put right, so the step goes on from there with no fix round spent; or drop the step, which ends its Runners, keeps the builder's worktree, and puts the step's ticket back to ready so it can be started again without a new plan (a step with no ticket simply ends). To a step a check of whose ticket could not start the user says: run the checks again, which has the checks run afresh on the same work in the same worktree once the program is there, with no fix round spent, so the step goes on from their results; or drop the step, as above.", json!({
            "step": s,
            "word": { "type": "string", "description": "Exactly one of the words the step waits with: start it again, or run the checks again; or drop the step" },
            "users_words": { "type": "string", "description": "What the user said, unchanged" },
        }), &["step", "word", "users_words"]),
        tool("wait_for", "Wait until a Runner has ended, then return how: its cause, its report, and its refusals. The report is the Runner's account; raw results of checks are in the record. For a Runner given the Claude program's tools it waits on after the Runner has ended, while the step goes on, until the screener has returned, and gives you that return in place of the Runner's report. For a Runner whose card says the research limit holds, it also comes back at that limit while the Runner is still at work, marked at_the_research_limit, and again each time the same length of time passes: how long it has run, and what the Gate's own record holds of what it has found, the searches made and the pages and files read, with how many of each. The Gate does not end it at the limit: ask the user whether to stop it, and stop it with stop_runner on their word.", json!({ "session": s }), &["session"]),
        tool("stop_runner", "End a Runner at once, with what it is running. Its work is kept. Use it on the user's word.", json!({ "session": s }), &["session"]),
        tool(crate::research::GO_ON, &format!("Give a Runner that is at its research limit the user's answer to go on, with their own words, which the record keeps. Where the project's setting {} is '{}', its calls to the Gate are held from the limit until the user's answer: on this answer they are carried out, and on a stop with stop_runner they are not. The next coming back at the limit is one limit from now.", crate::names::WHILE_THE_ANSWER_IS_AWAITED, crate::research::HOLDS_ITS_CALLS), json!({
            "session": s,
            "users_words": { "type": "string", "description": "What the user said that tells it to go on, unchanged" },
        }), &["session", "users_words"]),
        tool("handled", "Mark an event in your inbox as handled, by its number.", json!({ "event": { "type": "integer" } }), &["event"]),
        tool("runner_record", "What the record holds about one Runner, now or from an earlier sitting: its task, the commands it ran with their exit codes as the Gate captured them, its refusals, its report and how it ended; and for a Runner given the Claude program's own tools, each search with the words searched for and each page read with its address, in the order they happened.", json!({ "session": s }), &["session"]),
        tool("card", "Read a card of the project's map. Start at /index.md to see what there is.", json!({ "path": { "type": "string", "description": "From the root of the cards, such as /index.md or /gate/guard.md" } }), &["path"]),
        tool("map_standing", "What the project's map holds, level by level: each part, its parts, its connections and its stories. Says what cannot be so as it stands, and what nobody has decided yet. Call it before working on the map with the user, and after a change, to know what to take to them next.", json!({}), &[]),
        tool("proposals", "The proposals Retros have made: changes that would make the next piece of work go better, each with the entries of the record it rests on. Those waiting for the user come first, the most often seen first. One seen only once is held back until it is seen again. A Retro is started with start_step and the pattern retro.", json!({}), &[]),
        tool("decide_proposal", "Adopt or decline a proposal, on the user's own words. An adopted WorkBook entry is written by the Gate into a layer of guidance: the project's own, or what COPE ships. Any other kind of change is recorded as adopted and is to be made by hand, and the Gate says so.", json!({
            "name": { "type": "string", "description": "The proposal's name" },
            "decision": { "type": "string", "description": "adopt or decline" },
            "users_words": { "type": "string", "description": "What the user said that decides it, unchanged" },
            "layer": { "type": "string", "description": "For an adopted WorkBook entry or change to the PlayBook: project, for this project alone, or shipped, which changes the WorkBook or the PlayBook itself for everyone who uses it. Left out, it is project" },
        }), &["name", "decision", "users_words"]),
        tool("first_contact", "Run First Contact on a folder that already holds code: the Gate reads the facts, then Runners propose the parts of the whole project and of its larger parts, read each part's code for what it does, find the stories, and a second Runner checks every claim against the code. Nobody is asked anything while it runs. It gives the project's taxonomy, its code graph and its ontology, every card marked as extracted and reviewed by nobody, and a card that says how right it came out. It returns at once; use wait_for_first_contact. If it was stopped, starting it again goes on from where it stood.", json!({
            "users_words": { "type": "string", "description": "What the user said that agrees to having the code mapped, unchanged" },
        }), &["users_words"]),
        tool("wait_for_first_contact", "Wait until First Contact has ended, and get what it came to: how each stage ended, the counts that say how right it came out, and the card they are written on. It may take a long while.", json!({}), &[]),
        tool("facts", "Read the facts of the project's files and write them as the card /facts/files-and-uses.md: the kinds of file, the folders, and what uses what. The Gate reads them from the files, with no agent's reading in them, and writes nothing but that card. Call it before a map is proposed from code that is already there, and again when the code has changed.", json!({}), &[]),
        tool("propose_map", "Put a mapper's proposed map to the Gate. It is held against the files there are: a part's files must be there, and no file may be given to two parts. If it holds, each part is written as a card marked as extracted and not reviewed, its files are tied to it, the connections are written, and the whole is held up against the code at once. Only onto a project that has no parts yet.", json!({
            "session": { "type": "string", "description": "The mapper whose report holds the proposed map" },
            "users_words": { "type": "string", "description": "What the user said that agrees to having the code mapped, unchanged" },
        }), &["session", "users_words"]),
        tool("tie_files", "Tie files to a part of the map on the user's word, taking them from whichever part had them. For putting right what a proposed map got wrong. Each name is a file, a pattern, or a folder, which means everything in it.", json!({
            "part": { "type": "string", "description": "The part's card, such as /dynamics.md" },
            "files": { "type": "array", "items": { "type": "string" } },
            "users_words": { "type": "string", "description": "What the user said, unchanged" },
        }), &["part", "files", "users_words"]),
        tool("map_against_code", "Hold the project's map up against its code. The Gate reads what uses what from the files and, by the files tied to each part, says which connections the code confirms, what one part's code uses of another's with no connection joining them, and which connections no code shows. It decides nothing: take each difference to the user, who says whether the map or the code is to change.", json!({}), &[]),
        tool("look_at_map", "Look at another project's map, from this project, before it is brought in: for a port, once the user has named the original's folder. The Gate itself reads the original's settings and its folder of cards, read only, and starts no Runner. It returns the original's name and how many parts, connections, behaviours, stories and journeys it found, and how many links to cards that are not carried will be turned into plain words. Nothing is written anywhere, in the original or here. Where the original has no map it says so: tell the user to run COPE in the original's folder first.", json!({
            "original": { "type": "string", "description": "The original project's folder, as a whole path on this machine" },
        }), &["original"]),
        tool("bring_in_map", "Bring another project's whole map into this project, for a port, once the user has seen what look_at_map returned and given their word. Only into a project with no parts yet, and only once. The parts, connections, behaviours, stories and journeys are carried, each marked with where it came from; this project's own card keeps its name and goal, with the original's goal beside it; links to cards that are not carried become plain words, and the reply lists them. The map's checks are run on a copy first: if they fail, nothing is written, and the fault is the original map's own, put right by running COPE in the original's folder. Nothing is written in the original. From then on the copy is this project's own. The original's folder becomes this project's source folder, judged as write_setting judges one: a folder that could not be the source folder is refused, and nothing is written. A port has one original. Afterwards where_am_i says, under brought_in, which project the map came from and on which day, and each part not yet ported: a part with no file of this project's own tied to it yet, which is not a fault and not missing code.", json!({
            "original": { "type": "string", "description": "The original project's folder, as a whole path on this machine, as given to look_at_map" },
            "users_words": { "type": "string", "description": "What the user said that agrees to bringing the map in, unchanged" },
        }), &["original", "users_words"]),
        tool("taxonomy", "The kinds of thing there are in this project's workspace: the WorkBooks there are and the kinds each brings, the WorkBooks this project stands on, its kinds, and any of its files that are of no kind.", json!({}), &[]),
        tool("stand_on", "Name the WorkBooks this project stands on, once the user has said what it is to be written in or what kind of project it is. Their kinds become the project's. A WorkBook is added and never taken away by this.", json!({
            "workbooks": { "type": "array", "items": { "type": "string" }, "description": "Their names, as taxonomy lists them" },
            "users_words": { "type": "string", "description": "What the user said, unchanged" },
        }), &["workbooks", "users_words"]),
        tool("change_card", "Change a card of the map, once the user has agreed the change. The Gate makes it on a copy, runs the map's checks on the copy, and makes it for real only if they are met. Steps are exact: add_line, replace_line and remove_line work on one bullet of a section; add_line makes the section it names, whatever its name, at the end of the card when the card has none, and adds the line to it; set_text replaces a section's text; set_front changes the title or description; add_connection joins two parts on the card of the part they are both in, and the Gate names it; remove_connection takes one away by its name; reviewed marks a part that was extracted from the code as gone over by the user, and is used only on their word for that part; open_into changes which stories one step of a journey opens into, and leaves what the user does and what they see as they are; rename changes a part's title everywhere it is used, on the user's word: on its card, in the rows of every Connections table and in the Who of every story step that names it, all tried together and written only if the map's checks are met. The card's file keeps its name. set_front with the title of a part is this same act. A title that a part beside it already has is refused.", json!({
            "card": { "type": "string", "description": "Such as /gate/guard.md" },
            "steps": { "type": "array", "items": { "type": "object", "properties": {
                "op": { "type": "string", "description": "add_line, replace_line, remove_line, set_text, set_front, add_connection, remove_connection, reviewed, open_into or rename" },
                "section": { "type": "string", "description": "The section's heading, such as Behaviours or Purpose" },
                "old": { "type": "string", "description": "For replace_line and remove_line: the line as it is now, word for word, without its dash" },
                "new": { "type": "string", "description": "The new line or text, without a dash. For rename: the part's new title" },
                "key": { "type": "string", "description": "For set_front: title or description" },
                "from": { "type": "string", "description": "For add_connection: the title of the part, or the outside thing, it starts at" },
                "to": { "type": "string", "description": "For add_connection: the title of the part, or the outside thing, it ends at" },
                "carries": { "type": "string", "description": "For add_connection: what crosses it, in the user's words" },
                "id": { "type": "string", "description": "For remove_connection: its name, such as C2" },
                "step": { "type": "integer", "description": "For open_into: the number of the journey's step in its table" },
                "stories": { "type": "array", "items": { "type": "string" }, "description": "For open_into: the cards of the stories the step opens into, such as /stories/picking-up-an-item.md. Each must be a story on the map" } }, "required": ["op"] } },
            "users_words": { "type": "string", "description": "What the user said that agrees to this change, unchanged" },
        }), &["card", "steps", "users_words"]),
        tool("write_setting", &format!("Write one named setting of the project, only on the user's own words: to the project's settings file and to the settings the running Gate holds, so it takes hold at once with no restart. Only these settings may be written, and any other name is refused: {}. A value in a shape the setting does not take is refused. Without the user's words nothing is written. The record keeps the setting, its old value, its new one and the user's words.", crate::settings::listed()), json!({
            "setting": { "type": "string", "description": "The setting's name, exactly as listed above" },
            "value": { "description": "Its new value, in the shape the setting takes" },
            "users_words": { "type": "string", "description": "What the user said that agrees to this setting, unchanged" },
        }), &["setting", "value", "users_words"]),
        tool("remove_dead_ties", "Remove every tie to a part that is not there, only on the user's words. A tie is the card that ties files to a part; it is dead where its part is gone. Asked without the user's words it removes nothing and changes no card: it lists every tie card whose part is not there, with the part it names and the files on each, puts that list on the record under a number of its own, and returns the number as `shown`. Show the user the list, whole, before asking for their word. Asked with the user's words, it removes anything only where `shown` is the number of such a list on the record whose cards and files are the same as what would go now; the user's word is then given after that list. With their words and no `shown`, or a `shown` that is not the number of such a list, or a list whose cards or files differ from what would go now, it removes nothing and returns the list again under a new number, saying why. Given a list so named, it removes at once every tie card whose part is gone, and only those; any files still on them are then tied to no part. A tie to a part that is there is never removed. It is tried on a copy and written only if it adds no fault the map did not already have: where it would, nothing is removed and the answer names the fault. The record keeps the user's words, the `shown` they were given against, and each card removed with the files it tied.", json!({
            "users_words": { "type": "string", "description": "What the user said that agrees to the removal, unchanged. Left out to have the list first" },
            "shown": { "type": "integer", "description": "The number the list was shown by, which the user saw before giving their words" },
        }), &[]),
        tool("move_part", "Move a part to sit inside a different part, on the user's words. The part's card's file stays where it is: only what it says it is part of changes, and its inner parts, its stories and its ties go with it unchanged. It is refused, with the list, while a connection or a story step still names it where it is: clear those first. It cannot be moved into itself or into a part inside it, the project's own card cannot be moved, and a move that would put it beside a part with the same title is refused. A move that would make a name in a connection or a story step come to mean another part is refused, naming the card and the part. It is tried on a copy and written only if the map's checks are met.", json!({
            "part": { "type": "string", "description": "The card of the part that moves, such as /pouch.md" },
            "into": { "type": "string", "description": "The card of the part it is to sit inside, such as /inventory.md" },
            "users_words": { "type": "string", "description": "What the user said that agrees to this move, unchanged" },
        }), &["part", "into", "users_words"]),
        tool("remove_part", "Remove a part from the map, only on the user's words; it is tried first. Asked without the user's words it removes nothing and changes no card; it writes one numbered record entry, which comes back as `shown`, and returns what the removal would take: the counts of the parts (the part and every part inside it), the inner parts, the stories that belong to any of them and the files that would be tied to no part, with their lists and the ties that would go; every connection it would take, between a part that would go and one that stays, each by its card, its row, its id and its two ends; and each journey step whose link into a story that would go would be taken out. Show the user all of it, whole, before asking for their word. It also says, with the list, where the removal would be refused: while a story that belongs to a part that stays still passes through a part that would go (the user changes or removes that story first); while a ticket that is neither landed nor withdrawn, a decision ticket among them, points at a card that would go (a part, a story or a tie, or a section of one); and always for the project's own card, which cannot be removed. The try comes back with the number it was shown by, as `shown`. Asked with the user's words, it is refused, with those lists, where the try says it would be; it removes nothing and returns the new try, with its own number, unless `shown` is the number of the try of this part the user was shown and what would go now is what that try showed; otherwise it removes what the try lists: the part's card and those of the parts inside it, their stories and the cards that tie their files, whose files are then tied to no part; the connections listed; and the journey links listed, the steps themselves staying. All of it is tried together on a copy and written only if the map's checks are met. Landed tickets, specs and the record are left as they are; the record keeps the user's words and the list of what went.", json!({
            "part": { "type": "string", "description": "The card of the part to remove, such as /pouch.md" },
            "users_words": { "type": "string", "description": "What the user said that agrees to the removal, unchanged, given after they saw what the try returned. Left out for the try" },
            "shown": { "type": "integer", "description": "With the user's words: the number of the try the user was shown, as the Gate returned it. Left out for the try" },
        }), &["part"]),
        tool("create_card", "Add a new card to the map, once the user has agreed it. Checked the same way as a change. A part of the project is a Node that says what it is part_of. A story is a Story that says which part it walks in owned_by, with its steps. A journey is a Journey, with its steps: what the user does, what they see, and which stories each step opens into. A journey's step that opens into no story is kept and listed as still open; one that names a story not on the map is not kept.", json!({
            "card": { "type": "string", "description": "Where it goes, such as /gate/merger.md, /stories/picking-up-an-item.md for a story, or /journeys/playing-a-round.md for a journey" },
            "type": { "type": "string", "description": "Node for a part, Story for a story, Journey for a journey, or Artifact, Note and so on" },
            "title": s, "description": { "type": "string", "description": "One sentence" },
            "part_of": { "type": "string", "description": "For a part: the card of the part it is a part of, such as /project.md" },
            "owned_by": { "type": "string", "description": "For a story: the card of the part whose parts it walks, such as /project.md" },
            "purpose": s, "behaviours": { "type": "array", "items": { "type": "string" } },
            "steps": { "type": "array", "description": "For a story: its steps in order. Each is taken by one part of the part it walks, or by something its connections reach, named by its title. For a journey: its steps in order, from the user's side", "items": { "type": "object", "properties": {
                "who": { "type": "string", "description": "For a story: the part that takes the step, by its title. Every step of a story needs it" },
                "does": { "type": "string", "description": "For a story: what that part does. For a journey: what the user does" },
                "sees": { "type": "string", "description": "For a journey: what the user sees. Every step of a journey needs it" },
                "opens_into": { "type": "array", "items": { "type": "string" }, "description": "For a journey: the cards of the stories the step opens into, such as /stories/picking-up-an-item.md. Each must be a story on the map. Left out where the story is not written yet" } }, "required": ["does"] } },
            "users_words": { "type": "string", "description": "What the user said that agrees to this, unchanged" },
        }), &["card", "type", "title", "description", "purpose", "users_words"]),
        tool("keep_spec", "Keep a spec the user has agreed. The spec comes from a spec-writer's report, which you have shown the user. The Gate sets it out as a card, marked as reviewed by the user, and checks it like any change to the map.", json!({
            "session": { "type": "string", "description": "The spec-writer whose report holds the spec" },
            "card": { "type": "string", "description": "Where the spec goes, such as /specs/word-count.md" },
            "title": s,
            "users_words": { "type": "string", "description": "What the user said that agrees to this spec, unchanged" },
        }), &["session", "card", "title", "users_words"]),
        tool("propose_plan", "Put a slicer's tickets to the Gate's checks. If they are met the tickets are written as proposed, and none can be built yet. If not, nothing is written and you are told why.", json!({ "session": { "type": "string", "description": "The slicer whose report holds the tickets" }, "spec": { "type": "string", "description": "The spec card the tickets were cut from" } }), &["session", "spec"]),
        tool("approve_plan", "Approve a proposed plan, so that its tickets can be built as what blocks them lands. Read what the checks said first. You approve that the plan is sound; you do not judge the code.", json!({ "plan": { "type": "integer" } }), &["plan"]),
        tool("withdraw", "Withdraw a ticket that builds, or a whole plan, only on the user's words. A withdrawn ticket is kept and reads as withdrawn: it frees no ticket that builds, but the decision tickets that waited on it are freed as open questions, and the try lists them as `decision_tickets`; it is left off the open work, and cannot be built or landed. Every ticket that waits on one that goes goes with it, and so on down. A ticket that has landed is never withdrawn. Called without the user's words it withdraws nothing and returns the list of what would go, with any ticket being built and the Runners on it, and the number it was shown by: show the user the list, whole. A ticket with nothing waiting on it and no Runner on it is withdrawn at once on the user's words. Anything else is withdrawn only by a call that carries the user's words, given after they saw the list, with `shown` set to that list's number; if what would go has changed since, nothing is withdrawn and the new list is returned. A ticket that is being built is never withdrawn at once: after the list, any step under way on it ends, its Runners are stopped and their work (their copies of the code) is dropped.", json!({
            "ticket": { "type": "string", "description": "The ticket's name. Give this or plan, not both" },
            "plan": { "type": "integer", "description": "The plan's number, to withdraw every ticket of it that has not landed" },
            "users_words": { "type": "string", "description": "What the user said that withdraws it, unchanged. Left out to have the list first" },
            "shown": { "type": "integer", "description": "The number of the list the user was shown, as the Gate returned it" },
        }), &[]),
        tool("change_ticket", "Change a ticket's words on the user's word, which is the approval of the change: its title, what it delivers, its checks, its file paths and the cards it points at. Give only what changes; what is left out stays as it is. Only until a Runner has started on it: a ticket that is proposed, waiting or ready, with no Runner on it. A ticket being built, one that has landed and one that is withdrawn are refused. What a ticket waits on is never changed. The changed ticket is put to the same tests the plan's proposing puts a ticket to, finding each check's program on this machine among them, and where one fails nothing is changed and you are told why. The record keeps the old words, the new words and the user's.", json!({
            "ticket": { "type": "string", "description": "The ticket's name" },
            "title": { "type": "string", "description": "Its new title" },
            "delivers": { "type": "string", "description": "What it delivers, in its new words" },
            "checks": { "type": "array", "items": { "type": "object", "properties": { "program": s, "args": { "type": "array", "items": { "type": "string" } }, "limit_secs": { "type": "integer" } }, "required": ["program"] }, "description": "Its checks, all of them, as a slicer gives them" },
            "paths": { "type": "array", "items": { "type": "string" }, "description": "Its file paths, all of them" },
            "cards": { "type": "array", "items": { "type": "string" }, "description": "The cards it points at, all of them, such as /gate/tracker.md. Its spec stays first" },
            "users_words": { "type": "string", "description": "What the user said that approves this change, unchanged" },
        }), &["ticket", "users_words"]),
        tool("write_decision_ticket", "Write a decision ticket: one open question whose answer is a decision of the user's, kept beside the tickets that build so that it is not lost. Write one only for a question that can be stated sharply now, whether or not it can be answered now. A question too vague for that gets no ticket. Write it only with the user's words agreeing to its question, passed on unchanged, and with the cards it came from. It is open as soon as it is written, and nothing is built from it. To the user, call it by its name and never by its id.", json!({
            "name": { "type": "string", "description": "The words the ticket is called by. No decision ticket that is still open may have the same name" },
            "question": { "type": "string", "description": "The one question, stated sharply" },
            "cards": { "type": "array", "items": { "type": "string" }, "description": "The cards it came from, such as /gate/tracker.md. At least one" },
            "waits_on": { "type": "array", "items": { "type": "string" }, "description": "The ids of the tickets it waits on, decision tickets or tickets that build. Left out where it waits on nothing" },
            "type": { "type": "string", "description": "Conversation, which is the only type there is yet. May be left out" },
            "users_words": { "type": "string", "description": "What the user said that agrees to this question, unchanged" },
            "for_chart": { "type": "boolean", "description": "True where the ticket is written for the chart that is open. You never say which chart: only one is open at a time. Left out, the ticket belongs to no chart. With no chart open, a ticket written for the chart is refused" },
        }), &["name", "question", "cards", "users_words"]),
        tool("make_chart", "Make the chart of one piece of planning, once the user has agreed its destination. The Gate keeps it as a card with four parts: Destination, Decisions so far, Not yet specified and Out of scope. Open decisions are not listed on it: they are the open decision tickets. Only one chart is open at a time: a second is refused until the first is finished. One with no name, no destination or no words of the user's is refused, and nothing is written.", json!({ "name": s, "destination": s, "users_words": s }), &["name", "destination", "users_words"]),
        tool("read_chart", "Read the chart that is open, whole: its destination, the lines under each of its parts, and its open decisions, which are the open decision tickets that belong to it, each with how it stands. Open decisions are not written on the chart. With no chart open it is refused.", json!({}), &[]),
        tool("add_chart_line", "Add one line to the chart that is open, on the user's word. Under Not yet specified goes a question that can be seen coming and cannot yet be asked sharply. Under Out of scope goes what was ruled beyond the destination, and only with its reason. Under Decisions so far goes only the line of a closed decision ticket that the Gate said it could not write when the ticket closed. The line is tried against the map's checks before it is kept.", json!({ "under": s, "line": s, "reason": s, "users_words": s }), &["under", "line", "users_words"]),
        tool("remove_chart_line", "Take one line away from under Not yet specified on the chart that is open, on the user's word, once it has become a decision ticket or been ruled out. Give the line as it stands, word for word, without its dash.", json!({ "line": s, "users_words": s }), &["line", "users_words"]),
        tool("finish_chart", "Ask the Gate whether the chart that is open is finished, when the user says the planning is done. Pass their words on unchanged: they are recorded as their word, and they do not make it finished. The Gate says it is finished only when no decision ticket that belongs to it is open and nothing stands under Not yet specified. Until both hold it says what is left.", json!({ "users_words": s }), &["users_words"]),
        tool("read_decision_ticket", "Read one decision ticket whole: its name, its question, its type, the cards it came from, what it waits on by name, where it stands, and its answer once it is settled.", json!({ "ticket": { "type": "string", "description": "The ticket's id" } }), &["ticket"]),
        tool("open_decision_tickets", "The open decision tickets, each with how it stands: it can be taken now, it is waiting on what is named, or it is taken up. Those that can be taken now are also given apart. Settled ones are not among them. To the user, call each by its name and never by its id.", json!({}), &[]),
        tool("take_up_decision_ticket", "Take up a decision ticket that can be taken now, so that nothing else takes it. It stays taken up until it is closed or put down. One that is waiting, already taken up or settled is refused.", json!({ "ticket": { "type": "string", "description": "The ticket's id" } }), &["ticket"]),
        tool("put_down_decision_ticket", "Put down a decision ticket that was taken up and not settled, so that it can be taken up afresh. Only on the user's own word, passed on unchanged.", json!({
            "ticket": { "type": "string", "description": "The ticket's id" },
            "users_words": { "type": "string", "description": "What the user said that puts it down, unchanged" },
        }), &["ticket", "users_words"]),
        tool("close_decision_ticket", "Close a decision ticket with the answer in the user's words, passed on unchanged. The answer is kept on the ticket. Any open one may be closed, whether it is waiting, taken up, or neither: it need not be taken up first. Closing it frees what waited only on it. One that is already settled is refused. Where the ticket belongs to the chart, the Gate writes its line on the chart itself, and the reply says so, or says why the line was not written.", json!({
            "ticket": { "type": "string", "description": "The ticket's id" },
            "answer": { "type": "string", "description": "The answer, in the user's own words, unchanged" },
        }), &["ticket", "answer"]),
        tool("start_work", "Start a piece of your own work by a PlayBook, which you name. Say what the work is about, what must be settled for it to be done, and the cards it starts from, which may be none. The Gate records the start, and hands back the name the work goes by from then on, the PlayBook's method word for word with its version, each card you named, whole, and for each card one link from those a pointer: where the card is, its title and what it is about. Follow the method as it is written. Open each pointer that bears on the subject before you put anything to the user. The Gate does not search the map by words, so name every card that already holds a decision on the subject. A link that leads to no card gives no pointer, and the reply says which link it was. A PlayBook that is not there, or a card that is not on the map, is refused, and nothing is started.", json!({
            "playbook": { "type": "string", "description": "The name the PlayBook gives itself. It is found by that name beside the PlayBook the project's settings name, and no setting has to name it" },
            "about": { "type": "string", "description": "What the work is about" },
            "must_be_settled": { "type": "string", "description": "What must be settled for the work to be done" },
            "cards": { "type": "array", "items": { "type": "string" }, "description": "The cards the work starts from, such as /gate/desk.md. Left out where it starts from a subject the user names and no card" },
        }), &["playbook", "about", "must_be_settled"]),
        tool("fix_round", "When a checker's runs show a ticket's checks were not met: resume the builder and give it those raw results. Then wait for it, and have the work checked again. The settings say how many rounds there may be. It is refused, with why, where the checker's last run of a check of its ticket could not start, or where the builder or the checker belongs to a step that waits for the user's word: no fix round is spent on either.", json!({ "builder": s, "checker": s, "reviewer": { "type": "string", "description": "A ticket-reviewer whose report names things missing, where there is one" } }), &["builder", "checker"]),
        tool("land", "Ask the Gate to land a ticket on the integration branch. The Gate lands it only if every check the ticket gives was run by the checker and came back clean, a ticket-reviewer found everything the ticket delivers in the change, and the change stays inside the ticket's paths. You do not decide this; you ask, and the Gate says.", json!({ "ticket": s, "builder": s, "checker": s, "reviewer": { "type": "string", "description": "The ticket-reviewer that read this builder's change against the ticket" } }), &["ticket", "builder", "checker", "reviewer"]),
        tool("standing", "What has landed on the integration branch and is not yet in the project's own branch. This is what you show the user before asking for the final merge.", json!({}), &[]),
        tool("final_merge", "Merge the integration branch into the project's own branch. Only on the user's own word, given after you showed them what stands. Pass the commit you showed them: if the work has moved on since, the Gate refuses.", json!({ "commit": { "type": "string", "description": "The commit the user was shown and approved" } }), &["commit"]),
    ]
}

// The Orc's tools read the record through the Ledger's queries (spec 08, R6 and R7): index views where only indexed
// fields are read, otherwise the whole entries of only the sessions and kinds that are needed.

/// The index views of the tasks of the record: what the research readers ask of a task, with no byte read.
fn task_views(ledger: &Ledger) -> Vec<Value> {
    ledger.select_views(&Query::all().kind(kinds::TASK))
}

/// What the research functions ask of the record about `session`: the index views of every task, and the whole latest
/// report of each session that was handed its report as its screener. Nothing else of the record is read.
fn entries_for_the_door(ledger: &Ledger, session: &str) -> Vec<Value> {
    let mut out = task_views(ledger);
    let screeners: std::collections::BTreeSet<String> = out.iter()
        .filter(|v| crate::research::screens(&v["body"]).any(|s| s == session))
        .filter_map(|v| v["session"].as_str().map(String::from))
        .filter(|s| s != session)
        .collect();
    for screener in &screeners {
        out.extend(ledger.select_entries(&Query::all().session(screener).kind(kinds::REPORT).newest(1)));
    }
    out.sort_by_key(|e| e["n"].as_u64().unwrap_or(0));
    out
}

/// The events for the Orc that no later entry says were handled, from the index, oldest first: each `(n, view)`.
fn unhandled_events(ledger: &Ledger, only: Option<&str>) -> Vec<Value> {
    let views = ledger.select_views(&Query::all().kinds(&[kinds::HANDLED, kinds::EVENT_FOR_THE_ORC]));
    let done: std::collections::BTreeSet<u64> = views.iter().filter(|v| v["kind"] == kinds::HANDLED).filter_map(|v| v["body"]["event"].as_u64()).collect();
    views.into_iter()
        .filter(|v| v["kind"] == kinds::EVENT_FOR_THE_ORC && !done.contains(&v["n"].as_u64().unwrap_or(0)))
        .filter(|v| only.is_none_or(|s| v["session"] == s))
        .collect()
}

fn summary(s: &crate::gate::Session) -> Value {
    json!({ "session": s.id, "role": s.role, "ticket": s.ticket, "state": if s.closed { "ended" } else if s.ended { "ending" } else { "running" }, "cause": s.cause })
}

// carries out: desk:lists-open-decision-tickets
/// Where things stand: the project, its goal, the Runners, and the inbox. The Orc is given this, and so is the
/// page. The inbox is a view: the events in the log that no later entry says were handled. The open decision
/// tickets are listed here once, apart from the plan, as the Tracker gives them, so the Orc and the page cannot
/// disagree. The store is asked for no single ticket: the page reads this every few seconds.
pub fn situation(g: &crate::gate::Gate) -> Value {
    let decisions = crate::decisions::can_be_taken_now(g);
    let inbox: Vec<Value> = unhandled_events(&g.ledger, None).iter()
        .map(|e| json!({ "event": e["n"], "session": e["session"], "why": e["body"]["why"], "more": e["body"]["more"] })).collect();
    let brought_in = g.ledger.select_views(&Query::all().kind(kinds::MAP_BROUGHT_IN));
    let mut runners: Vec<Value> = g.sessions.values().map(summary).collect();
    runners.sort_by_key(|r| r["session"].as_str().unwrap_or("").to_string());
    json!({
        "project": g.project.to_string_lossy(),
        "set_up": !g.settings.is_null(),
        "goal": g.settings["goal"],
        "frontend": format!("http://127.0.0.1:{}/", g.port),
        "runners": runners,
        "inbox": inbox,
        "steps": g.runs.values().map(|run| crate::engine::standing(g, run)).collect::<Vec<_>>(),
        // What Retros have proposed that the user has not yet decided.
        "proposals": crate::retro::kept(&g.ledger.dir).iter().filter(|p| p["decided"].is_null()).map(|p| json!({ "name": p["name"], "kind": p["kind"], "about": p["about"] })).collect::<Vec<_>>(),
        // First Contact, where one was started in this sitting: whether it still runs, and the stage it is at.
        "first_contact": g.first_contact.as_ref().map(|f| json!({ "running": f["running"], "stage": f["stage"], "result": f["result"] })),
        // Said plainly, so that a tracker that could not be asked is not read as a plan with no tickets.
        "tickets_could_not_be_read": g.tickets.list().err(),
        // The plan: each ticket by the name it is started and landed by, with its state.
        "tickets": g.tickets.list().unwrap_or_default().iter().map(|t| json!({ "ticket": t["name"], "title": t["title"], "state": t["state"], "waits_on": t["blocked_by"] })).collect::<Vec<_>>(),
        // The open work: the tickets of the plan that have neither landed nor been withdrawn (spec 07, E1). A
        // withdrawn ticket is shown above, as withdrawn, and is left off this.
        "open_work": g.tickets.list().unwrap_or_default().iter().filter(|t| t["state"] != crate::names::states::LANDED && t["state"] != crate::names::states::WITHDRAWN).map(|t| json!({ "ticket": t["name"], "title": t["title"], "state": t["state"] })).collect::<Vec<_>>(),
        // Said plainly, as for the plan. Where the store could not be asked there is no list at all, and not an
        // empty one, so that it is not read as no open decisions.
        "decision_tickets_could_not_be_read": decisions.as_ref().err(),
        // The open decision tickets, which are no part of the plan: each by its name with its id beside it, how
        // it stands, which is the mark on one that can be taken now and on one that is taken up, and for one that
        // is waiting what it waits on, each by name. Settled ones are not among them.
        "open_decision_tickets": decisions.as_ref().ok().map(|d| d["open"].clone()),
        // The chart that is not finished: its card, its name, its destination character for character, and how
        // many lines stand under what is not yet specified. Null where no chart is open.
        "chart": crate::chart::open(g).map(|chart| json!({ "card": chart.card, "name": chart.name, "destination": chart.destination, "not_yet_specified": chart.not_yet_specified })),
        // A map brought in (spec 07, C7): from which project, its folder, on which day, and the parts not yet
        // ported. Null where none was.
        "brought_in": crate::bringin::seen(&brought_in, crate::cards::bundle(g).ok().as_deref()),
    })
}

/// What a tool for decision tickets is given, read strictly. An argument that is left out, or given as null, is
/// left out. One that is given in a shape its tool does not take is kept against the call, by its name and the
/// shape it must have, and the call is then refused for every such argument at once.
struct Given<'a> {
    args: &'a Value,
    against: Vec<String>,
}

impl<'a> Given<'a> {
    fn to(args: &'a Value) -> Given<'a> {
        Given { args, against: Vec::new() }
    }

    /// How a refusal says what an argument was given as.
    fn shape(of: &Value) -> &'static str {
        match of {
            Value::Null => "nothing",
            Value::Bool(_) => "true or false",
            Value::Number(_) => "a number",
            Value::String(_) => "a string",
            Value::Array(_) => "a list",
            Value::Object(_) => "an object",
        }
    }

    /// An argument that must be a string.
    fn string(&mut self, argument: &str) -> Option<&'a str> {
        match &self.args[argument] {
            Value::Null => None,
            Value::String(text) => Some(text.as_str()),
            other => {
                self.against.push(format!("`{argument}` must be a string, and was given as {}", Given::shape(other)));
                None
            }
        }
    }

    /// An argument that must be true or false.
    fn boolean(&mut self, argument: &str) -> Option<bool> {
        match &self.args[argument] {
            Value::Null => None,
            Value::Bool(so) => Some(*so),
            other => {
                self.against.push(format!("`{argument}` must be true or false, and was given as {}", Given::shape(other)));
                None
            }
        }
    }

    /// An argument that must be a list in which every entry is a string. Left out, it is a list of nothing.
    fn strings(&mut self, argument: &str) -> Vec<String> {
        let must = format!("`{argument}` must be a list in which every entry is a string");
        match &self.args[argument] {
            Value::Null => Vec::new(),
            Value::Array(entries) => match entries.iter().find(|entry| !entry.is_string()) {
                None => entries.iter().filter_map(|entry| entry.as_str().map(String::from)).collect(),
                Some(other) => {
                    self.against.push(format!("{must}, and an entry of it was given as {}", Given::shape(other)));
                    Vec::new()
                }
            },
            other => {
                self.against.push(format!("{must}, and was given as {}", Given::shape(other)));
                Vec::new()
            }
        }
    }

    /// Whether everything that was read was given in a shape its tool takes. Where something was not, the call
    /// is refused, naming each such argument.
    fn as_its_tool_takes_it(self) -> Result<(), String> {
        if self.against.is_empty() {
            return Ok(());
        }
        Err(format!("the call was not carried out, and nothing was changed: {}", self.against.join("; ")))
    }
}

/// The ticket a tool for decision tickets is to act on. With none named, or an empty one, it is refused in the
/// words every other tool uses.
/// Why no fix round may be spent on a builder and a checker, where none may (spec 07, A4): the builder or the checker
/// belongs to a step that waits for the user's word, which only the user's word moves on; or the checker's last run
/// of a check of its ticket could not start, which is the machine's fault and not the work's.
fn no_fix_round_for(g: &crate::gate::Gate, builder: &str, checker: &str) -> Option<String> {
    if let Some(run) = g.runs.values().find(|run| run.waits.is_some() && run.sessions.values().any(|s| s == builder || s == checker)) {
        return Some(format!("{builder} belongs to the step {}, which waits for the user's word: {}. No fix round is spent on it; give the step the user's word with answer_step", run.id, run.waits.clone().unwrap_or_default()));
    }
    let mut last: Vec<(Value, Value)> = Vec::new();
    let checkers = g.ledger.select_entries(&Query::all().session(checker).kinds(&[kinds::CALL, kinds::RESULT, kinds::REFUSAL]));
    for run in ledger::calls(&checkers, checker).into_iter().filter(|c| c.tool == "run") {
        if let Some(result) = run.result {
            last.retain(|(args, _)| *args != run.args);
            last.push((run.args, result));
        }
    }
    let could_not: Vec<String> = last.iter().filter(|(_, r)| r["ending"] == crate::names::COULD_NOT_START).map(|(_, r)| {
        let args = strings(&r["check"]["args"]).iter().map(|a| format!("{a:?}")).collect::<Vec<_>>().join(" ");
        format!("the check {} {args} {}: {}", r["check"]["program"].as_str().unwrap_or(""), crate::names::COULD_NOT_START, r["could_not_start"]["windows_said"].as_str().unwrap_or(""))
    }).collect();
    if could_not.is_empty() {
        return None;
    }
    Some(format!("{} No fix round is spent on a check that could not start: once the program is there, have the checks run again", could_not.join("; ")))
}

/// Spec 07, B6: an act of the Orc's that builds on what the named sessions returned goes through the one check first,
/// so a report held as unscreened is built on by none of them. The refusal names it as withheld, and holds nothing of it.
fn builds_on(shared: &Shared, sessions: &[Option<&str>]) -> Result<(), String> {
    let g = crate::gate::lock(shared);
    sessions.iter().flatten().try_for_each(|s| crate::research::may_hand(&entries_for_the_door(&g.ledger, s), s, s, crate::research::To::Other("the Orc's acts")))
}

fn named(ticket: Option<&str>) -> Result<&str, String> {
    ticket.filter(|id| !id.is_empty()).ok_or_else(|| "no ticket was named".to_string())
}

fn call(shared: &Shared, name: &str, a: &Value) -> Result<Value, String> {
    let text = |k: &str| a[k].as_str().filter(|s| !s.is_empty());
    match name {
        "where_am_i" => {
            let mut v = situation(&crate::gate::lock(&shared));
            // Which of the three the folder is. A Gate that is up is in a folder that is set up.
            v["folder_is"] = json!(crate::setup::EXISTING_PROJECT);
            v["you_are"] = json!("the Orc. You talk with the user and ask the Gate to act. You decide nothing the user has not decided, and you pass the user's words on unchanged.");
            v["frontend_note"] = json!("The user can open the frontend address in a browser to see the map and what is running.");
            Ok(v)
        }
        "start_runner" => {
            let pointers = strings(&a["pointers"]);
            dispatch::start(shared, &Ask { role: text("role").ok_or("no role was named")?, ticket: text("ticket"), question: text("question"), worktree_of: text("worktree_of"), pointers: if pointers.is_empty() { None } else { Some(&pointers) }, hand_in: None, one_tier_up: a["one_tier_up"] == true })
        }
        "runner_record" => {
            let name = text("session").ok_or("no session was named")?;
            let g = crate::gate::lock(&shared);
            // Only this session's entries are read whole, with the task views and the screeners' reports the one check asks.
            let own = g.ledger.select_entries(&Query::all().session(name));
            let mine: Vec<&Value> = own.iter().collect();
            if mine.is_empty() {
                return Err(format!("the record holds nothing for a session called {name}"));
            }
            let of = |kind: &str| mine.iter().filter(|e| e["kind"] == kind).map(|e| e["body"].clone()).collect::<Vec<_>>();
            // Spec 07, B6: a task that holds a report not yet screened, and such a report, go through the one check, and
            // the reply names what was withheld.
            let task_entry = mine.iter().find(|e| e["kind"] == kinds::TASK);
            let all = entries_for_the_door(&g.ledger, name);
            let task_held = task_entry.is_some_and(|e| crate::research::holds_unscreened(&all, e));
            let task = if task_held { Value::Null } else { task_entry.map(|e| e["body"].clone()).unwrap_or(Value::Null) };
            let report_held = crate::research::may_hand(&all, name, name, crate::research::To::Other("the Orc")).err();
            let commands: Vec<Value> = ledger::calls(&own, name).iter().filter(|c| c.tool == "run").filter_map(|c| c.result.as_ref().map(|r| json!({ "command": c.args, "exit_code": r["exit_code"], "output": r["output"] }))).collect();
            let mut said = json!({
                "session": name,
                "role": task_entry.map(|e| e["body"]["role"]["name"].clone()), "task": task["task"], "write_set": task["write_set"],
                "commands_run_as_the_gate_captured_them": commands,
                "refusals": of(kinds::REFUSAL).iter().map(|r| json!({ "rule": r["rule"], "why": r["why"], "count": r["count"] })).collect::<Vec<_>>(),
                "report_its_own_account": if report_held.is_some() { None } else { of(kinds::REPORT).into_iter().next().or_else(|| of(kinds::REPORT_PASSED_ON_MARKED).into_iter().next()) },
                "end": of(kinds::END).into_iter().next(),
                "calls": mine.iter().filter(|e| e["kind"] == kinds::CALL).count(),
                // Spec 07, B5: what it searched for and the pages it read with the Claude program's own tools, in
                // the order they happened.
                "searches_and_pages_read": crate::research::found(&own, name),
            });
            if task_held {
                said["task_withheld"] = json!(format!("{}: the task of {name} holds what a Runner given the Claude program's own tools returned, not yet screened, as the task of its screener", crate::names::WITHHELD_UNSCREENED));
            }
            let holds_report = !said["report_its_own_account"].is_null();
            if let Some(why) = report_held {
                said["report_withheld"] = json!(why);
            }
            // Spec 07, B6: in place of a report held as unscreened, its screener's return; and the mark of outside
            // text on a research report.
            let book = crate::playbook::in_force(&g.project, &g.settings).ok().map(|(b, _)| b);
            crate::research::hand_to_orc(&mut said, &all, name, holds_report, book.as_deref());
            Ok(said)
        }
        "card" => {
            let g = crate::gate::lock(&shared);
            let path = cards::name(text("path").unwrap_or("/index.md"));
            Ok(json!({ "card": path, "text": cards::read(&cards::bundle(&g)?, &path)? }))
        }
        "map_standing" => {
            let g = crate::gate::lock(&shared);
            Ok(crate::ontology::standing(&cards::bundle(&g)?))
        }
        "taxonomy" => {
            let g = crate::gate::lock(&shared);
            crate::taxonomy::standing(&g.project, &g.settings)
        }
        "proposals" => Ok(crate::retro::list(shared)),
        "decide_proposal" => crate::retro::decide(shared, text("name").ok_or("no proposal was named")?, text("decision").unwrap_or(""), text("users_words").unwrap_or(""), text("layer")),
        "first_contact" => crate::firstcontact::start(shared, text("users_words").unwrap_or("")),
        "wait_for_first_contact" => crate::firstcontact::wait(shared),
        "facts" => crate::scan::facts(&mut crate::gate::lock(&shared)),
        "propose_map" => builds_on(shared, &[text("session")]).and_then(|_| crate::scan::propose(shared, text("session").ok_or("no session was named")?, text("users_words").unwrap_or(""))),
        "tie_files" => crate::bindings::tie(shared, text("part").ok_or("no part was named")?, &strings(&a["files"]), text("users_words").unwrap_or("")),
        "map_against_code" => {
            // The files are read with the Gate let go of, so that nothing else waits on a large repository.
            let (project, settings) = {
                let g = crate::gate::lock(&shared);
                (g.project.clone(), g.settings.clone())
            };
            crate::conformance::of(&project, &settings)
        }
        // Spec 07, C1 and C2: the look at another project's map. The folders are read with the Gate let go of, and
        // nothing is written.
        "look_at_map" => {
            let (project, settings) = {
                let g = crate::gate::lock(&shared);
                (g.project.clone(), g.settings.clone())
            };
            crate::bringin::look(&project, &settings, a["original"].as_str().unwrap_or(""))
        }
        // Spec 07, C1, C3 and C6: bringing the original's map in, on the user's words, through the one copying step.
        "bring_in_map" => crate::bringin::bring_in(shared, a["original"].as_str().unwrap_or(""), text("users_words")),
        "stand_on" => {
            let words = text("users_words").ok_or("the WorkBooks a project stands on are named on the user's own word, and none was given")?;
            let mut g = crate::gate::lock(&shared);
            let (project, mut settings) = (g.project.clone(), g.settings.clone());
            let now = crate::taxonomy::stand_on(&project, &mut settings, &strings(&a["workbooks"]))?;
            g.settings = settings;
            let _ = g.ledger.add(crate::names::senders::LIBRARY, kinds::WORKBOOKS_NAMED, json!({ "workbooks": now, "users_words": words }));
            crate::taxonomy::standing(&g.project, &g.settings)
        }
        // A chart's card is the Gate's to make and to change, through its own tools for a chart and no other.
        "change_card" => {
            let card = text("card").ok_or("no card was named")?;
            if crate::chart::is_chart(&crate::gate::lock(&shared), card) {
                return Err("a chart is changed only through the Gate's own tools for a chart, and not with change_card. Nothing was changed".into());
            }
            // A change to a part's title is the act that renames the part, by either step.
            crate::parts::change_card(shared, card, &a["steps"], text("users_words").unwrap_or(""))
        }
        "write_setting" => crate::settings::write(shared, text("setting").ok_or("no setting was named")?, &a["value"], text("users_words")),
        "move_part" => crate::parts::move_part(shared, text("part").ok_or("no part was named")?, text("into").ok_or("no part to move it into was named")?, text("users_words").unwrap_or("")),
        "remove_dead_ties" => crate::bindings::remove_dead_ties(shared, text("users_words"), a["shown"].as_u64()),
        "remove_part" => crate::parts::remove_part(shared, text("part").ok_or("no part was named")?, text("users_words"), a["shown"].as_u64()),
        "create_card" => {
            if a["type"].as_str().map(str::trim) == Some("Chart") {
                return Err("a chart is made with make_chart, and not with create_card: the Gate keeps one chart open at a time".into());
            }
            mapchange::change(shared, text("card").ok_or("no card was named")?, mapchange::What::NewCard(a), text("users_words").unwrap_or(""))
        }
        // Making a chart. What was given is read strictly, as it is for the decision tickets.
        "make_chart" => {
            let mut given = Given::to(a);
            let (name, destination, users_words) = (given.string("name"), given.string("destination"), given.string("users_words"));
            given.as_its_tool_takes_it()?;
            crate::chart::make(&mut crate::gate::lock(&shared), name.unwrap_or(""), destination.unwrap_or(""), users_words.unwrap_or(""))
        }
        "read_chart" => crate::chart::read(&crate::gate::lock(&shared)),
        // A line added to the open chart, or taken away from it. What was given is read strictly, as it is for
        // the decision tickets, and no card is taken: the chart is the one that is open.
        "add_chart_line" => {
            let mut given = Given::to(a);
            let (under, line, reason, users_words) = (given.string("under"), given.string("line"), given.string("reason"), given.string("users_words"));
            given.as_its_tool_takes_it()?;
            crate::chart::add_line(&mut crate::gate::lock(&shared), under.unwrap_or(""), line.unwrap_or(""), reason.unwrap_or(""), users_words.unwrap_or(""))
        }
        "remove_chart_line" => {
            let mut given = Given::to(a);
            let (line, users_words) = (given.string("line"), given.string("users_words"));
            given.as_its_tool_takes_it()?;
            crate::chart::remove_line(&mut crate::gate::lock(&shared), line.unwrap_or(""), users_words.unwrap_or(""))
        }
        // Asking whether the open chart is finished. The user's words are read strictly, and no card is taken.
        "finish_chart" => {
            let mut given = Given::to(a);
            let users_words = given.string("users_words");
            given.as_its_tool_takes_it()?;
            crate::chart::finish(&mut crate::gate::lock(&shared), users_words.unwrap_or(""))
        }
        "keep_spec" => builds_on(shared, &[text("session")]).and_then(|_| plan::keep_spec(shared, text("session").ok_or("no session was named")?, text("card").ok_or("no card was named")?, text("title").ok_or("the spec needs a title")?, text("users_words").unwrap_or(""))),
        "propose_plan" => builds_on(shared, &[text("session")]).and_then(|_| plan::propose(shared, text("session").ok_or("no session was named")?, text("spec").ok_or("no spec card was named")?)),
        "approve_plan" => plan::approve(shared, a["plan"].as_u64().ok_or("no plan was named")?),
        // The acts on decision tickets are the Tracker's. What was given is read strictly and handed on as it was
        // given: an argument in a shape its tool does not take is refused here, before the Tracker is asked, and
        // is not quietly changed into one it does take. Nothing else is decided here.
        "write_decision_ticket" => {
            let mut given = Given::to(a);
            let (name, question, kind, users_words) = (given.string("name"), given.string("question"), given.string("type"), given.string("users_words"));
            let (cards, waits_on) = (given.strings("cards"), given.strings("waits_on"));
            let for_chart = given.boolean("for_chart");
            given.as_its_tool_takes_it()?;
            crate::decisions::write_for(&mut crate::gate::lock(&shared), &crate::decisions::Asked { name: name.unwrap_or(""), question: question.unwrap_or(""), kind, cards: &cards, waits_on: &waits_on, users_words: users_words.unwrap_or("") }, for_chart == Some(true))
        }
        "read_decision_ticket" => {
            let mut given = Given::to(a);
            let ticket = given.string("ticket");
            given.as_its_tool_takes_it()?;
            crate::decisions::read(&crate::gate::lock(&shared), named(ticket)?)
        }
        "open_decision_tickets" => crate::decisions::can_be_taken_now(&crate::gate::lock(&shared)),
        // Withdrawing is the Tracker's. What was given is read strictly, as it is for the decision tickets.
        "withdraw" => {
            let mut given = Given::to(a);
            let (ticket, users_words) = (given.string("ticket"), given.string("users_words"));
            let number = |given: &mut Given, argument: &str| match &a[argument] {
                Value::Null => None,
                v => v.as_u64().or_else(|| {
                    given.against.push(format!("`{argument}` must be a whole number, and was given as {}", Given::shape(v)));
                    None
                }),
            };
            let (plan, shown) = (number(&mut given, "plan"), number(&mut given, "shown"));
            given.as_its_tool_takes_it()?;
            crate::withdraw::withdraw(shared, &crate::withdraw::Asked { ticket: ticket.filter(|t| !t.is_empty()), plan, users_words, shown })
        }
        // Changing a ticket's words is the Tracker's. What was given is read strictly, as it is for the decision
        // tickets.
        "change_ticket" => {
            // What a ticket waits on is never changed, so a call that names it is refused whole.
            if let Some(argument) = ["waits_on", "blocked_by"].into_iter().find(|k| !a[*k].is_null()) {
                return Err(format!("what a ticket waits on cannot be changed, and `{argument}` was given. Nothing was changed"));
            }
            let mut given = Given::to(a);
            let (ticket, title, delivers, users_words) = (given.string("ticket"), given.string("title"), given.string("delivers"), given.string("users_words"));
            let given_or_not = |given: &mut Given, argument: &str| if a[argument].is_null() { None } else { Some(given.strings(argument)) };
            let (paths, cards) = (given_or_not(&mut given, "paths"), given_or_not(&mut given, "cards"));
            let checks = match &a["checks"] {
                Value::Null => None,
                Value::Array(entries) if entries.iter().all(Value::is_object) => Some(entries.clone()),
                other => {
                    given.against.push(format!("`checks` must be a list in which every entry is an object, and was given as {}", Given::shape(other)));
                    None
                }
            };
            given.as_its_tool_takes_it()?;
            crate::reword::reword(shared, &crate::reword::Asked { ticket: named(ticket)?, title, delivers, checks, paths, cards, users_words })
        }
        "take_up_decision_ticket" => {
            let mut given = Given::to(a);
            let ticket = given.string("ticket");
            given.as_its_tool_takes_it()?;
            crate::decisions::take_up(&mut crate::gate::lock(&shared), named(ticket)?)
        }
        "put_down_decision_ticket" => {
            let mut given = Given::to(a);
            let (ticket, users_words) = (given.string("ticket"), given.string("users_words"));
            given.as_its_tool_takes_it()?;
            crate::decisions::put_down(&mut crate::gate::lock(&shared), named(ticket)?, users_words.unwrap_or(""))
        }
        "close_decision_ticket" => {
            let mut given = Given::to(a);
            let (ticket, answer) = (given.string("ticket"), given.string("answer"));
            given.as_its_tool_takes_it()?;
            crate::decisions::close(&mut crate::gate::lock(&shared), named(ticket)?, answer.unwrap_or(""))
        }
        // Starting a piece of the Orc's own work is the Desk's. What was given is read strictly, as it is for the
        // decision tickets: cards given in a shape the tool does not take are refused, and not quietly left out.
        "start_work" => {
            let mut given = Given::to(a);
            let (playbook, about, must_be_settled) = (given.string("playbook"), given.string("about"), given.string("must_be_settled"));
            let cards = given.strings("cards");
            given.as_its_tool_takes_it()?;
            crate::work::start(&mut crate::gate::lock(&shared), &crate::work::Asked { playbook: playbook.unwrap_or(""), about: about.unwrap_or(""), must_be_settled: must_be_settled.unwrap_or(""), cards: &cards })
        }
        "fix_round" => {
            let (builder, checker) = (text("builder").ok_or("no builder was named")?, text("checker").ok_or("no checker was named")?);
            if let Some(why) = no_fix_round_for(&crate::gate::lock(&shared), builder, checker) {
                return Err(why);
            }
            builds_on(shared, &[Some(builder), Some(checker), text("reviewer")])?;
            dispatch::fix_round(shared, builder, checker, text("reviewer"))
        }
        "land" => builds_on(shared, &[text("builder"), text("checker"), text("reviewer")]).and_then(|_| land::land(shared, text("ticket").ok_or("no ticket was named")?, text("builder").ok_or("no builder was named")?, text("checker").ok_or("no checker was named")?, text("reviewer").ok_or("no reviewer was named: a ticket lands only when a ticket-reviewer has found everything it delivers in the change")?)),
        "standing" => land::standing(&crate::gate::lock(&shared)),
        "final_merge" => land::final_merge(shared, text("commit").ok_or("no commit was named")?),
        "start_step" => crate::engine::start(shared, text("pattern").ok_or("no pattern was named")?, text("ticket"), text("question"), &a["notes"], &strings(&a["pointers"])),
        "wait_for_step" => crate::engine::wait(shared, text("step").ok_or("no step was named")?),
        "answer_step" => crate::engine::answer(shared, text("step").ok_or("no step was named")?, text("word").unwrap_or(""), text("users_words").unwrap_or("")),
        "wait_for" => {
            let mut name = text("session").ok_or("no session was named")?.to_string();
            let asked = name.clone();
            let mut g = crate::gate::lock(&shared);
            loop {
                let name = &mut name;
                let closed = g.session(name)?.closed;
                // Spec 07, B11: a research Runner ended on the user's stop is waited on until what comes of the stop is
                // settled, and where it was taken up once more, the wait is for the session taken up.
                if closed && !crate::research::stop_settled(&g, name) {
                    g = shared.1.wait(g).unwrap_or_else(|e| e.into_inner());
                    continue;
                }
                // A Runner at work is asked of the index alone; whole entries are read only once it has closed.
                let record = if closed { entries_for_the_door(&g.ledger, name) } else { task_views(&g.ledger) };
                if let Some(again) = closed.then(|| crate::research::taken_up_as(&record, name)).flatten() {
                    *name = again;
                    continue;
                }
                let from = crate::research::taken_up_from(&record, name);
                // Spec 07, B6: a report held as unscreened is waited on until its screener has returned, while the step
                // it is part of goes on, so that the Orc is handed that return in its place.
                let step_going_on = g.runs.values().any(|run| run.ended.is_none() && run.waits.is_none() && run.sessions.values().any(|s| s == name.as_str() || Some(s) == from.as_ref()));
                let name = name.as_str();
                if closed && crate::research::screener_to_come(&record, name, step_going_on) {
                    g = shared.1.wait(g).unwrap_or_else(|e| e.into_inner());
                    continue;
                }
                let s = g.session(name)?;
                if s.closed {
                    // Spec 07, B6: the report goes through the one check, and the reply names what was withheld.
                    let held = crate::research::may_hand(&record, name, name, crate::research::To::Other("the Orc")).err();
                    let out = json!({
                        "session": s.id, "role": s.role, "cause": s.cause, "report": if held.is_some() { None } else { s.report.clone() },
                        "report_in_the_shape_asked_for": !s.marked,
                        "refusals": { "plain": s.plain, "probing": s.probing },
                        "used": s.tokens,
                        "note": "The report is the Runner's own account. What its checks showed is in the record, captured by the Gate.",
                    });
                    // A2: a Runner that could not start is told apart, with which program and what Windows said.
                    let mut out = out;
                    let holds_report = held.is_none() && s.report.is_some();
                    if let Some(why) = held {
                        out["report_withheld"] = json!(why);
                    }
                    // Spec 07, B6: in place of a report held as unscreened, its screener's return; and the mark of
                    // outside text on a research report.
                    let book = crate::playbook::in_force(&g.project, &g.settings).ok().map(|(b, _)| b);
                    crate::research::hand_to_orc(&mut out, &record, name, holds_report, book.as_deref());
                    if let Some(failed) = &s.could_not_start {
                        out["ending"] = json!(crate::names::COULD_NOT_START);
                        out["could_not_start"] = failed.clone();
                    }
                    // Spec 07, B11: the wait for a research Runner ended on the user's stop is the wait for the session
                    // taken up; where it hands in no report, or none could be taken up, the reply holds the list from
                    // the record and the words that there is no report.
                    if let Some(from) = &from {
                        out["taken_up_from"] = json!(from);
                    }
                    if name != asked.as_str() {
                        out["asked_for"] = json!(asked);
                    }
                    for (k, v) in crate::research::no_report(&g, name).and_then(|v| v.as_object().cloned()).into_iter().flatten() {
                        out[k] = v;
                    }
                    // The Orc has now been given how this session ended, so the event saying it ended is handled.
                    let ended: Vec<u64> = unhandled_events(&g.ledger, Some(name)).iter().filter(|e| e["body"]["why"] == crate::names::RUNNER_ENDED).filter_map(|e| e["n"].as_u64()).collect();
                    for n in ended {
                        let _ = g.ledger.add(senders::ORC, kinds::HANDLED, json!({ "event": n, "by": "wait_for" }));
                    }
                    return Ok(out);
                }
                // Nothing here is ended for how long it takes. Spec 07, B11: at the research limit of a session it
                // holds for, the wait comes back with what the session has found, and the session goes on.
                g = match crate::research::until_limit(&g, name) {
                    Some(left) if left.is_zero() => return Ok(crate::research::at_limit(&mut g, name)),
                    Some(left) => shared.1.wait_timeout(g, left).map(|(g, _)| g).unwrap_or_else(|e| e.into_inner().0),
                    None => shared.1.wait(g).unwrap_or_else(|e| e.into_inner()),
                };
            }
        }
        "stop_runner" => {
            let name = text("session").ok_or("no session was named")?;
            let mut g = crate::gate::lock(&shared);
            // Spec 07, B11: the stop of a research Runner, one whose task says the research limit holds for it, ends it
            // on its own words, and it is taken up once more as it closes, to hand in its report with what it has. The
            // reply comes once that is settled, or once the bound is past: the session taken up, or the list from the
            // record and the words that there is no report, or that it is still being settled. Any other stop is a
            // plain stop.
            if !crate::research::stops_to_hand_in(&g, name) {
                return Ok(dispatch::stop(&mut g, name, "the user said stop"));
            }
            let mut said = dispatch::stop(&mut g, name, crate::research::STOPPED_TO_HAND_IN);
            // The wait has a bound, so the Orc's call always comes back: past it, the reply holds what is known and
            // the words that the take-up is still being settled.
            let until = std::time::Instant::now() + crate::research::stop_wait(&g.settings);
            while !crate::research::stop_settled(&g, name) {
                let left = until.saturating_duration_since(std::time::Instant::now());
                if left.is_zero() {
                    break;
                }
                g = match shared.1.wait_timeout(g, left) {
                    Ok((g, _)) => g,
                    Err(e) => e.into_inner().0,
                };
            }
            if !crate::research::stop_settled(&g, name) {
                for (k, v) in crate::research::still_settling(&g, name).as_object().cloned().into_iter().flatten() {
                    said[k] = v;
                }
                return Ok(said);
            }
            match crate::research::taken_up_as(&task_views(&g.ledger), name) {
                Some(again) => {
                    said["taken_up_as"] = json!(again);
                    said["note"] = json!(format!("{name} was ended on the user's word and taken up once more as {again}, with the one instruction to hand in its report with what it has. Wait for it with wait_for; its report is checked, screened and kept like any other."));
                }
                None => {
                    for (k, v) in crate::research::no_report(&g, name).and_then(|v| v.as_object().cloned()).into_iter().flatten() {
                        said[k] = v;
                    }
                }
            }
            Ok(said)
        }
        crate::research::GO_ON => {
            let name = text("session").ok_or("no session was named")?;
            let said = crate::research::go_on(&mut crate::gate::lock(&shared), name, text("users_words"));
            // Its held calls are looked at again at once.
            shared.1.notify_all();
            said
        }
        "handled" => {
            let n = a["event"].as_u64().ok_or("no event was named")?;
            let mut g = crate::gate::lock(&shared);
            g.ledger.add(senders::ORC, kinds::HANDLED, json!({ "event": n })).map_err(|e| e.to_string())?;
            Ok(json!({ "handled": n }))
        }
        "set_up" => Err("this folder is already set up for COPE".into()),
        "correct_folder" => Err("this folder is set up for COPE, and a folder that is set up cannot be corrected into one that is not".into()),
        other => Err(format!("the Gate has no tool called {other}")),
    }
}

/// What the Gate tells the Orc in a folder that is not set up, once the user has said which of the two it is.
fn why_as_corrected(folder_is: &str) -> String {
    let next = if folder_is == crate::setup::NEW_PROJECT {
        "If they want a project here, ask what the project is for and what done looks like, then call set_up with their words."
    } else {
        "Setting the folder up writes into it, so ask the user for their yes first. Then call set_up with their goal if they gave one, and with none if not: what is there can be mapped before anyone says what it is for."
    };
    format!("This folder is not set up for COPE. The user has said it is {folder_is}, and the Gate goes on as they said. The Gate has started nothing and written nothing here. {next} A correction holds for this sitting only until the folder is set up. Tell the user so: if the sitting ends before then the correction is not kept, and at its next start the Gate says again what it found by itself.")
}

/// The Gate in a folder that is not a COPE project: it answers, says which of the two it is, a new project or code
/// that is not yet a COPE project, and touches nothing, until the user has
/// the folder set up. It returns what was made then, with the corrections the user made before it, each to be
/// written to the record as one entry, and nothing if the session ended first.
pub fn serve_unset(project: &std::path::Path) -> Option<(Value, Vec<Value>)> {
    use crate::setup::{CODE_NOT_YET_A_PROJECT, NEW_PROJECT};
    let stdin = io::stdin();
    let mut out = io::stdout();
    // What the user has said the folder is, where they said the Gate found the wrong one. The Gate writes nothing
    // in a folder that is not set up, so each correction is held here, and is lost if the session ends first.
    let mut said_to_be: Option<&'static str> = None;
    let mut corrections: Vec<Value> = Vec::new();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let Ok(msg) = serde_json::from_str::<Value>(&line) else { continue };
        let Some(id) = msg.get("id").cloned() else { continue };
        let mut made = None;
        let result = match msg["method"].as_str().unwrap_or("") {
            "initialize" => json!({ "protocolVersion": msg["params"]["protocolVersion"].as_str().unwrap_or("2025-06-18"), "capabilities": { "tools": {} }, "serverInfo": { "name": "cope", "version": env!("CARGO_PKG_VERSION") } }),
            "tools/list" => json!({ "tools": tools() }),
            "tools/call" => {
                let args = &msg["params"]["arguments"];
                // Which of the two it is is read at each call, and is not kept: the folder is the user's, and may
                // change. What the user has said it is instead is kept, and goes before what the Gate finds.
                let folder_is = said_to_be.unwrap_or_else(|| crate::setup::which(project));
                let (said, is_error) = if msg["params"]["name"] == "set_up" {
                    match crate::setup::set_up_as(project, args["goal"].as_str().unwrap_or(""), folder_is) {
                        Ok(v) => { made = Some(v.clone()); (v, false) }
                        Err(e) => (json!({ "refused": true, "why": e }), true),
                    }
                } else if msg["params"]["name"] == "correct_folder" {
                    let to = [NEW_PROJECT, CODE_NOT_YET_A_PROJECT].into_iter().find(|one| args["folder_is"] == *one);
                    let refused = |why: String| (json!({ "refused": true, "why": why }), true);
                    match (args["users_words"].as_str().filter(|words| !words.trim().is_empty()), to) {
                        (None, _) => refused("a correction is made in the user's own words, and none were given. Nothing was changed".into()),
                        (_, None) => refused(format!("a correction says the folder is one of two, in exactly these words: {NEW_PROJECT}, or {CODE_NOT_YET_A_PROJECT}. Nothing was changed")),
                        (_, Some(to)) if to == folder_is => refused(format!("the Gate already takes this folder as {to}, so there is nothing to correct")),
                        (Some(words), Some(to)) => {
                            corrections.push(json!({ "users_words": words, "from": folder_is, "to": to }));
                            said_to_be = Some(to);
                            (json!({ "set_up": false, "folder_is": to, "corrected_from": folder_is, "project": project.to_string_lossy(), "why": why_as_corrected(to) }), false)
                        }
                    }
                } else {
                    let why = if said_to_be.is_some() {
                        why_as_corrected(folder_is)
                    } else if folder_is == NEW_PROJECT {
                        "This folder is not set up for COPE, and it is empty: a new project. The Gate has started nothing and written nothing here. Tell the user that this is what the Gate found, before anything else. If they want a project here, ask what the project is for and what done looks like, then call set_up with their words.".to_string()
                    } else {
                        "This folder is not set up for COPE, and it holds files: code that is not yet a COPE project. The Gate has started nothing and written nothing here. Tell the user that this is what the Gate found, before anything else. Setting the folder up writes into it, so ask the user for their yes first. Then call set_up with their goal if they gave one, and with none if not: what is there can be mapped before anyone says what it is for.".to_string()
                    };
                    (json!({ "set_up": false, "folder_is": folder_is, "project": project.to_string_lossy(), "why": why }), false)
                };
                json!({ "content": [{ "type": "text", "text": said.to_string() }], "isError": is_error })
            }
            _ => json!({}),
        };
        if writeln!(out, "{}", json!({ "jsonrpc": "2.0", "id": id, "result": result })).and_then(|_| out.flush()).is_err() {
            break;
        }
        if let Some(made) = made {
            return Some((made, corrections));
        }
    }
    None
}

/// One message from the Orc, answered. Used by the standard-input loop and by the HTTP route `/orc`.
/// A notification (no id) is answered with nothing.
pub fn handle(shared: &Shared, msg: &Value) -> Option<Value> {
    {
        let Some(id) = msg.get("id").cloned() else { return None };
        let result = match msg["method"].as_str().unwrap_or("") {
            "initialize" => Ok(json!({
                "protocolVersion": msg["params"]["protocolVersion"].as_str().unwrap_or("2025-06-18"),
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "cope", "version": env!("CARGO_PKG_VERSION") },
            })),
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({ "tools": tools() })),
            "tools/call" => {
                let (name, args) = (msg["params"]["name"].as_str().unwrap_or("").to_string(), msg["params"]["arguments"].clone());
                // Every call the Orc makes is recorded, and recorded first.
                let recorded = crate::gate::lock(&shared).ledger.add(senders::ORC, kinds::CALL, json!({ "tool": name, "args": args }));
                let (v, is_error) = match recorded.map_err(|e| format!("the call could not be recorded, so it was not carried out: {e}")).and_then(|_| call(shared, &name, &args)) {
                    Ok(v) => (v, false),
                    Err(e) => (json!({ "refused": true, "why": e }), true),
                };
                let _ = crate::gate::lock(&shared).ledger.add(senders::ORC, if is_error { kinds::REFUSAL } else { kinds::RESULT }, v.clone());
                Ok(json!({ "content": [{ "type": "text", "text": v.to_string() }], "isError": is_error }))
            }
            m => Err(json!({ "code": -32601, "message": format!("no such method: {m}") })),
        };
        Some(match result {
            Ok(v) => json!({ "jsonrpc": "2.0", "id": id, "result": v }),
            Err(e) => json!({ "jsonrpc": "2.0", "id": id, "error": e }),
        })
    }
}

pub fn serve(shared: &Shared) {
    let stdin = io::stdin();
    let mut out = io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let Ok(msg) = serde_json::from_str::<Value>(&line) else { continue };
        let Some(reply) = handle(shared, &msg) else { continue };
        if writeln!(out, "{reply}").and_then(|_| out.flush()).is_err() {
            break;
        }
    }
}
