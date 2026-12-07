---
type: Spec
title: "The Gate outlives the seat"
description: "Today the Gate is started by the Orc's seat and ends with it. When the CLI closes the page stops being served, Runners still working are ended at once (or cut at a time limit, which conflicts with spe"
state: agreed
status: stable
verified: { by: human:author, at: 2026-11-20T13:50:49Z }
nodes: [/gate.md, /stories/12-closing-cope.md, /gate/specs/01-starting-a-confined-runner.md]
generated: { by: cope-gate/0.1.0, at: 2026-11-20T13:50:57Z }
---

# Problem

Today the Gate is started by the Orc's seat and ends with it. When the CLI closes the page stops being served, Runners still working are ended at once (or cut at a time limit, which conflicts with spec 01 clauses 8.11 and 11.6), and a fix round cannot resume a builder from an earlier sitting, because the agent host's name for the builder's session is kept only in the end entry.

# Solution

The Gate becomes one process per project that outlives the seat. A small relay program, started by the agent host as the seat's tool server, forwards the Orc's calls to the Gate's local listener and starts the Gate if none runs. Closing the CLI ends only the seat. Runners finish, the page is served, and events wait for the next Orc. Nothing ends by the clock. Only the user stops the Gate, by an Orc tool on their word in the CLI or by a shell command, never from the page alone. One Gate per project is held by an operating-system lock. The host's name for each session is written to the log when the host reports it, so a fix round can resume a builder from any earlier sitting or run of the Gate. No host hooks are used. No time limit can lose work.

# Behaviours

- **A1.** Closing the CLI ends only the seat. The Gate stays up, the page is served, and each Runner working at that moment goes on to its own end by a cause in spec 01 11.1.
  - **Value:** No Runner session ends for the seat's end. The Gate process stays alive. The page answers.
  - **Check:** Start the Gate and a seat. Have a stand-in Runner working. End the relay. The page still answers, the Gate process is alive, and the Runner ends by its report being accepted and not by any other cause.
- **A2.** Nothing ends by the clock: not the Gate, not a seat, not a Runner. This keeps spec 01 8.11 and 11.6. The Gate has no setting or timer that ends any of them for time passed.
  - **Value:** None. The only time-based events are the 'over what is usual' event of 8.7, which ends nothing, and the park of F1 below, which is a wait.
  - **Check:** Run a Gate with no seat and a Runner working, with the clock moved on by a year. The Gate, the Runner and the page are all still up. The settings list holds no setting that ends the Gate, a seat or a Runner for time.
- **A3.** A seat has ended when the relay's connection to the Gate drops. There is no timer.
  - **Value:** The Gate counts no Orc as seated from the moment of the drop, and the next seat is accepted at once.
  - **Check:** Kill the relay outright. The page shows no Orc seated, and a new relay's seat is accepted with no wait.
- **A4.** The page shows whether an Orc is seated.
  - **Value:** Shown as seated or not seated, and the page's read changes with the seat.
  - **Check:** Read the page's state before a seat, during it and after it ends. The three readings are: not seated, seated, not seated.
- **A5.** The relay ends with the seat. It leaves no process of its own, and the Gate it started is not ended by that.
  - **Value:** None of the relay remains after the seat ends. The Gate stays.
  - **Check:** End the host's session. The relay process is gone and the Gate is up. Run this once with a real agent host on this machine. The trial of 2026-11-20 found a process started detached by the tool server keeps running after Claude Code ends.
- **B1.** One Gate per project, held by a lock the operating system holds for the life of the process. A record in the Gate's folder names the Gate's address. A Gate that died leaves nothing that blocks the next start.
  - **Value:** At most one Gate process holds the lock for a project. After any death, however sudden, the next start needs nothing cleared away.
  - **Check:** Start a Gate. A second start is refused and names the first's address from the record. Kill the first outright. Start again: it starts, with nothing removed by hand.
- **B2.** A second Gate whose port is taken refuses to start and says so. The port comes from the project's settings, as now.
  - **Value:** Refusal names the port. No Gate is left running, and no lock is left held.
  - **Check:** Occupy the project's port with another program and start a Gate. It refuses, names the port, and exits. Release the port and start again: it starts.
- **B3.** A second seat in a project while one is seated is refused. The refusal names the seat that is seated and says when it started.
  - **Value:** The reply carries the seated one's name and start time as the Gate recorded them at seating. The first seat is not disturbed.
  - **Check:** Seat one relay, then seat a second. The second is refused with that name and time. The first still has its calls carried out.
- **B4.** The Gate listens only on the address that cannot be reached from another machine, and it is the same listener that serves the page, the Runners and the relay. This is spec 01 5.14, unchanged.
  - **Value:** Not reachable from another machine.
  - **Check:** Spec 01 D50, repeated with a seat connected.
- **C1.** The relay forwards the Orc's calls to the Gate's listener, carrying the Orc's secret, and returns the replies. It holds no state, no log and no limits of its own.
  - **Value:** Every call a stand-in host sends is carried out once by the Gate and its reply returned unchanged.
  - **Check:** Send a series of calls from a stand-in host through the relay. Compare the Gate's record of the calls and the replies with what the host sent and received.
- **C2.** When a seat is made and no Gate is running, the relay starts the Gate program of its own version, detached. It then waits for the Gate to come up. If the Gate has not come up in the wait, it says it could not, with the reason where it has one, such as the port being taken.
  - **Value:** The wait is 10 seconds, and is a setting.
  - **Check:** With no Gate running, make a seat: the Gate comes up and the seat is made. Then use a Gate program that never comes up: the seat reports it could not after the setting, with the setting changed to 3 seconds to show it is read. Then use a Gate that refuses because of a taken port: the reply names the port.
- **C3.** If the Gate dies under a seat that is still there, the seat's next call starts a new Gate, as C2. The call is carried out on the new Gate and the Orc is told in the reply that a new Gate was started. The new Gate does what the Session card already has the Gate do at every start: it finds the sessions that never recorded a close, and puts right what was left.
  - **Value:** One new Gate. The reply to that call says it was started anew.
  - **Check:** Seat a relay, kill the Gate outright, send a call. A new Gate is running, the call's result is returned with the statement, and the sessions with no end entry are listed as spec 01 D27 says.
- **C4.** A Gate stopped on the user's word stays stopped. A seat's next call does not start it. It is started again only when the user runs /cope again or says to start it. The Gate writes a mark in its folder that it was stopped on the user's word before it ends, and a start on the user's word clears it. A mark is never written for a death.
  - **Value:** No Gate started by a seat's call after a stop on the user's word. The reply says it is stopped and how it is started.
  - **Check:** Stop on the user's word, then send a call from the still-seated relay: no Gate is running, and the reply says it was stopped. Run /cope again, or give the start word: the Gate starts, and the mark is cleared. Compare with C3, where the Gate is killed and the next call does start one.
- **C5.** The Gate is stopped by an Orc tool on the user's word in the CLI, or by a shell command. It is never stopped from the page alone. How the Gate tells the user's word from the Orc's in the CLI is left to the Rules, as in spec 01 3.9 and 5.8. The Gate records the close, writes the mark of C4, releases the lock and the project, and ends.
  - **Value:** A stop from the page alone does nothing and is refused. A stop on the user's word ends the Gate.
  - **Check:** Ask for a stop from the page's route alone: refused, the Gate keeps running. Ask through the Orc's tool without the user's word: refused. Ask with it, and by the shell command: the Gate ends, the close is in the log, the lock is free.
- **C6.** With Runners working, a stop is refused and names them. It ends them only if the user then says so. When the user does, each is ended at once as spec 01 11.1 says, keeping its work and saved state, and then the Gate stops. For the shell command, saying so is a second explicit act, whose form is left to the build.
  - **Value:** The refusal lists every working Runner and its ticket. Ended within 2 seconds of the user's word. Nothing is stopped before it.
  - **Check:** Stop with two Runners working: refused, both named, both still working. Say to end them: both sessions end within 2 seconds, each with its worktree and saved state kept, and the Gate then stops.
- **D1.** With no Orc seated, the Gate starts nothing, checks nothing and lands nothing. It claims no ticket and starts no Runner. It runs no ticket's checks and lands nothing. The final merge never happens without the user. Runners already working finish by spec 01 as it is: a report is checked for its shape and recorded and its session ended. A Runner's end is not stopped. The user's word to stop a Runner, from the CLI or the page, still ends it at once. Finished work waits for the next Orc, and the Gate then goes on as in story 03.
  - **Value:** No claim, no start, no check run, no landing while no seat. Every one is done after a seat is made.
  - **Check:** End the seat while a Runner is working. The Runner hands in its report: it is recorded and its session ended. No check is run and nothing lands while there is no seat. Seat a new Orc: the finished work's checks are then run and it lands, as story 03 says.
- **D2.** Events wait for the next Orc. They are kept in the store as now, and the inbox is a view of that store.
  - **Value:** Every event stored while no seat is there is in the inbox of the next seat, unchanged.
  - **Check:** Have a Runner finish and a question stored while no seat. Make a seat: the inbox holds both. Kill the Gate and start it: the same events are there.
- **D3.** With no Orc seated, a Runner's question waits as long as it takes. The ten minutes of spec 01 10.2 count only while an Orc is seated, and start again at each seat: a question that waited an hour with no Orc seated gives the new Orc a fresh ten minutes. If a seat ends part way through, the count is dropped and starts again from nothing at the next seat.
  - **Value:** Park after the wait setting (10 minutes) of time while seated, counting from the latest seat, never before. No park for time while not seated.
  - **Check:** Set the wait to 5 seconds. Ask a question with no seat and leave it 60 seconds: the Runner is still waiting and not parked. Seat an Orc: it is parked at 5 seconds after the seat, not before. Seat, wait 3 seconds, end the seat, seat again: the park comes 5 seconds after the second seat.
- **E1.** A seat whose program is a different version from the running Gate refuses and says so, and offers to stop the old Gate. Two builds are different versions when their version string or their build stamp differs. The stop it offers is the stop of C5 and C6, so with Runners working it refuses and names them.
  - **Value:** The refusal names both versions and both stamps. No call is forwarded. The seat is not made.
  - **Check:** Seat a relay built with a different stamp but the same version string, and one with a different version string and the same stamp. Each is refused and the old Gate is untouched. Take the offer with Runners working: refused, naming them. Take it with none: the Gate stops, and the next seat starts the Gate of the relay's own version.
- **E2.** Settings are read again at each seat. A change that tightens takes effect at once. A change that loosens a safety setting is held until the user confirms it in the CLI, and reading again at a seat does not get round that. Which settings are safety settings is the Rules', as in spec 01 3.9 and 5.8. A tightened setting does not reach a Runner already working, since spec 01 fixes a task at its start (4.1 and 5.11).
  - **Value:** Tighter: in force at the next seat. Looser safety setting: not in force until confirmed in the CLI, however many seats are made. A Runner working keeps its scoped task.
  - **Check:** Edit the settings with the Gate up and no seat: tighten the confinement level, loosen it, and change a grant. At the next seat the tightened one is in force and a new Runner gets it. The loosened one is not in force, in this seat or after another. Confirm it in the CLI: it takes effect. A Runner working when the tightening was made still has its first scoped task.
- **F1.** The Orc's calls carry the Orc's secret, which is kept in the Gate's folder, outside every Runner's root and read set. The Gate serves the Orc's tools to no call without it, and a Runner's secret does not give them. The relay reads it from the folder.
  - **Value:** No secret, a made-up one, and a Runner's secret are each refused, and nothing is carried out. No Runner's file call reaches the Gate's folder.
  - **Check:** As spec 01 D48 and D49, but against the Orc's tools: refused each. A Runner's read, list and search of the Gate's folder are refused.
- **F2.** The hole, stated plainly. A granted program that runs the project's code can read the Orc's secret, because the operating system lets it, and the Guard does not see what it does. It could then do whatever the Orc can through the Gate. This is accepted as part of the hole already stated in spec 01 clause 8.8. It is not closed by anything here. Closing it needs the sandbox around granted commands that 8.8 says is missing.
  - **Value:** The statement is in spec 01 clause 8.8 and in this spec. No claim is made that the secret stops such a program.
  - **Check:** Read: clause 8.8 as amended carries the statement and names the Orc's secret.
- **G1.** The agent host's name for a session is written to the log when the host reports it. It is not left for the end entry. The entry is on disk before the part that recorded it carries on, as spec 01 12.4 says.
  - **Value:** One entry for each session, written when the host reports the name, and before the Runner is handed its task.
  - **Check:** Start a Runner on a stand-in host that reports a name. Kill the Gate outright the moment after. Restart: the log holds the name, tied to the session.
- **G2.** A fix round may resume a builder from any earlier sitting or run of the Gate, by that name from the log. The Guard is given the limits again and confirms before the resume, as 5.11 says. Where the host cannot resume it, nothing is started and the Dispatcher says so, as 5.12 says.
  - **Value:** Resumes from a name written in an earlier sitting and in an earlier run of the Gate. Never a fresh session by the Gate's choice.
  - **Check:** Run a builder, end the seat, kill the Gate, start a new Gate with a new seat, and ask for a fix round that resumes it: it resumes, with the limits given again first. Repeat with a stand-in host that cannot resume: nothing is started and the reply says so.
- **G3.** No host hooks are used to learn the name, or for anything else in this spec.
  - **Value:** No hook is set in the agent host's configuration by the Gate or the relay.
  - **Check:** Start a seat and a Runner against a real host, then read the host's configuration: it holds none set by the Gate or the relay.
- **H1.** The record keeps what these behaviours need as entries, so each can be audited. Added to the kinds in spec 01 12.2: a session's host name (G1), a seat made and a seat ended, and the Gate started, stopped on the user's word, and started anew after a death (C3).
  - **Value:** One entry for each of those, in order, with the chain of 12.2 unbroken.
  - **Check:** Run a sequence of seat, end seat, kill Gate, seat again, stop on the user's word. The log holds one entry for each, in order, and the chain check of D28 passes.
- **H2.** The cards agree. The sentence 'Ends a Runner that stops making progress or reaches its time limit.' is removed whole from the Gate card. The sentence 'Ends a Runner on the user's word, at its time limit, or when it stops making progress; starts a fresh one a tier up.' on the Dispatcher card is not removed whole; it is rewritten to 'Ends a Runner on the user's word; starts a fresh one a tier up.' The time limit that story 12 gives to the finish of Runners is removed. Statements that the Gate lives exactly as long as the Orc's session are changed to match this spec.
  - **Value:** No card or story says a Runner or the Gate is ended for time or for lack of progress.
  - **Check:** Search the cards and stories for 'time limit' and 'stops making progress': neither is found as a cause of ending a Runner. Story 12 holds no time limit. The Dispatcher card holds the rewritten sentence.

# Seams

- The Gate's local listener (spec 01 5.14), which already exists and already serves the page and the Runners. The relay, the page and the shell stop command are all driven through it. Most checks need only this seam and the Gate's folder.
- The Gate's folder, which already exists: the log, the lock, the record of the Gate's address, the mark of C4, and the Orc's secret. Checks read it, and kill the Gate outright, as spec 01 D27 and D30 do.
- The agent host's session start, which already exists as the Dispatcher's. A stand-in host that reports names, can refuse to resume, and can be told to ignore a hook stands in for it. A real host is used for A5 and G3.
- One new seam, the relay: a program, with the agent host on one side and the Gate's listener on the other. The seat's tool server must be a separate program, so a check can start it, kill it and give it a different version. It is the only new seam. It is not a second Gate: spec 01 5.13 is about the Gate being one process with one log, and the relay holds neither.

# Out of scope

- Standing orders for the Orc while no Orc is seated, such as keeping a plan building. See the notes.
- What the Rules decide: which settings are safety settings, and how the Gate tells the user's word from the Orc's in the CLI. Left to the Rules, as in spec 01 3.9 and 5.8.
- How the Orc's secret is made, and whether it is made again at each start of the Gate. Either way satisfies F1.
- What a seat is named, beyond the Gate recording a name and start time that B3 can quote.
- The form of the user's second word to a shell stop (C6), and the name of the shell command and the Orc's tools.
- What happens to a call that was already sent when the Gate died. C3 covers the next call only.
- Sandboxing granted commands (spec 01 8.8), and a Runner's own limits, which are unchanged.
- The wait for a Gate to come up, and the other settings here, are not given new meaning: they are settings in the Rules.

# Notes

- Settings this adds to spec 01 clause 14: the wait of a seat for a Gate it has started to come up, 10 seconds. The Gate's port is the project's setting, as now. Clause 14's 'Wait for an answer before parking' now counts only while an Orc is seated (D3).
- Amendments to spec 01 that this makes, agreed by the user with this spec and to be written into spec 01 when this is built: 10.2 and the setting in 14 (the wait counts only while seated); 11.4 and 12.3 (the host's session name is written when reported, not only in the end entry); 12.2 (the new entry kinds of H1); 8.8 (the Orc's secret, F2).
- Cards and stories to change: Gate card (the behaviours that the session is started by the host and lives exactly as long as it; 'When the CLI closes ...'; 'refuses a project another session has open'; the section 'How sessions reach it'; C18's 'the drop that says the CLI closed', which is now the relay's drop), the Session card, the Dispatcher card and story 12 (its Findings says the Gate lives exactly as long as the session).
- Reading of 'checks nothing' in D1: it means the ticket's checks run by the Tool runner before landing. The report-shape check of spec 01 10.3 and 11.1 is part of a Runner finishing, which this spec says goes on. Confirmed by the user on 2026-11-20.
- Reading of C3: the call that finds the Gate gone is carried out on the new Gate and not dropped. Confirmed by the user on 2026-11-20.
- This may be come back to later. The user may want the Orc to be able to leave standing orders, such as keeping a plan building while no Orc is seated. That would be a spec of its own, and D1 would then change.
- Found by a trial on 2026-11-20: on this machine a process started detached by the Orc's tool server keeps running after Claude Code ends. So a seat can start the Gate. Not yet tried: whether the agent host keeps an ended session long enough to resume it after a machine restart. If it does not, G2's second case applies (5.12): nothing is started and the Dispatcher says so. No behaviour here depends on the answer.
- Checks run on Windows with no Linux subsystem, as spec 01 section 13 says. I read the cards and the two stories named in the task, and did not read the trial write-ups: /spike/README.md or /gate/README.md. Earlier reports by spec-writer-553 and spec-writer-618 were not in my read set. I did not run any check.
