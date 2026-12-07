//! The names things go by in the log and in the PlayBook, each written once.
//!
//! A name that is written in one place and matched in another is a constant here, so that a slip in one of them
//! does not compile, and a change is made in one place.

/// The kinds of entry in the log (spec 01, 12.2).
pub mod kinds {
    /// A call a session made, written before it is carried out (12.4).
    pub const CALL: &str = "call";
    /// What came of a call that was carried out. Names its call by number.
    pub const RESULT: &str = "result";
    /// A call the Guard refused. Names its call by number.
    pub const REFUSAL: &str = "refusal";
    /// A Runner was asked for. Written before anything is made, and its number is the Runner's name.
    pub const RUNNER_ASKED_FOR: &str = "runner asked for";
    /// The scoped task a session was started with (4.1).
    pub const TASK: &str = "task";
    /// A session's end, with its cause and what it used.
    pub const END: &str = "end";
    /// A search a session made with the Claude program's own search tool, with the words searched for, taken from
    /// its output (spec 07, B5).
    pub const SEARCH_MADE: &str = "search made";
    /// A page a session read with the Claude program's own page reader, with its address, taken from its output.
    pub const PAGE_READ: &str = "page read";
    /// A research report was kept as a research record card (spec 07, B8): the card, the session whose report it
    /// keeps, and for the Internet the screener whose return it was written from.
    pub const RESEARCH_RECORD_KEPT: &str = "research record kept";
    /// A research report could not be kept as a card: the session whose report it is, and why.
    pub const RESEARCH_RECORD_NOT_KEPT: &str = "research record not kept";
    /// A report that was accepted.
    pub const REPORT: &str = "report";
    /// A report not in the shape asked for, sent back once.
    pub const REPORT_REFUSED: &str = "report refused";
    /// A report given back as it was handed in, with what did not hold of it. The session goes on.
    pub const REPORT_GIVEN_BACK: &str = "report given back";
    /// A second report not in the shape asked for, passed on marked (10.4).
    pub const REPORT_PASSED_ON_MARKED: &str = "report passed on marked";
    /// An agent pattern was read as a net, for the first time at this hash: its name, its hash, and what was found.
    pub const PATTERN_READ: &str = "pattern read";
    /// A piece of work has moved through an agent pattern: where it now is, and the token it came from.
    pub const TOKEN: &str = "token";
    /// Something the Orc should know of (12.12).
    pub const EVENT_FOR_THE_ORC: &str = "event for the Orc";
    /// The Orc has dealt with an event.
    pub const HANDLED: &str = "handled";
    /// Something a Retro should look at.
    pub const MARK_FOR_A_RETRO: &str = "mark for a Retro";
    /// A command or a session has run past its usual time (8.7). Nothing is ended by it.
    pub const OVER_WHAT_IS_USUAL: &str = "over what is usual";
    /// The Gate started.
    pub const START: &str = "start";
    /// The Gate closed.
    pub const CLOSE: &str = "close";
    /// A folder was made a COPE project.
    pub const PROJECT_SET_UP: &str = "project set up";
    /// The user said the Gate found the wrong one of the three in a folder that was not set up: their words, and
    /// what it was corrected from and to. Written when the folder is set up in that sitting.
    pub const FOLDER_CORRECTED: &str = "folder corrected";
    /// The first entry of every part of the record after the first (spec 08, R2): it names the part that was
    /// closed, the number and link of that part's last entry, and the SHA-256 of that part's whole file.
    pub const SEAL: &str = "seal";
    /// An Orc was seated.
    pub const SEAT_MADE: &str = "seat made";
    /// The Orc's seat ended.
    pub const SEAT_ENDED: &str = "seat ended";
    /// A landing began. Written before anything is committed.
    pub const LANDING_STARTED: &str = "landing started";
    /// A landing ended, landed or not.
    pub const LANDING_FINISHED: &str = "landing finished";
    /// A landing the Gate refused.
    pub const LANDING_REFUSED: &str = "landing refused";
    /// The final merge began.
    pub const FINAL_MERGE_STARTED: &str = "final merge started";
    /// The final merge ended, merged or not.
    pub const FINAL_MERGE_FINISHED: &str = "final merge finished";
    /// A final merge the Gate refused.
    pub const FINAL_MERGE_REFUSED: &str = "final merge refused";
    /// A slicer's tickets were checked as a plan.
    pub const PLAN_PUT_TO_THE_CHECKS: &str = "plan put to the checks";
    /// A plan's tickets were written as proposed.
    pub const PLAN_PROPOSED: &str = "plan proposed";
    /// A plan was approved.
    pub const PLAN_APPROVED: &str = "plan approved";
    /// A change to the map was asked for.
    pub const MAP_CHANGE: &str = "map change";
    /// A change to the map was made.
    pub const MAP_CHANGE_APPLIED: &str = "map change applied";
    /// A change to the map did not meet the map's checks.
    pub const MAP_CHANGE_REFUSED: &str = "map change refused";
    /// Another project's map was brought in (spec 07, C3): the original's name and folder, the day, its commit where
    /// it has one, and every link turned into plain words with the card it was on. No card's text.
    pub const MAP_BROUGHT_IN: &str = "map brought in";
    /// The raw result of a tool run on the map.
    pub const VERDICT: &str = "verdict";
    /// The WorkBooks a project stands on were named, on the user's word.
    pub const WORKBOOKS_NAMED: &str = "workbooks named";
    /// Files that landed were tied to the parts of the map they realise.
    pub const FILES_BOUND: &str = "files bound";
    /// The facts of a project's files were read and written as a card.
    pub const FACTS_READ: &str = "facts read";
    /// A map made from the code was put to the Gate.
    pub const MAP_PROPOSED: &str = "map proposed";
    /// What a Retro proposed was held against the record, and what held was kept.
    pub const PROPOSALS_KEPT: &str = "proposals kept";
    /// The user adopted or declined a proposal.
    pub const PROPOSAL_DECIDED: &str = "proposal decided";
    /// A stage of First Contact began or ended.
    pub const FIRST_CONTACT: &str = "first contact";
    /// A decision ticket was written: the ticket, its question, and the user's words agreeing to it.
    pub const DECISION_TICKET_WRITTEN: &str = "decision ticket written";
    /// A decision ticket was taken up, so that nothing else takes it: the ticket and its question.
    pub const DECISION_TICKET_TAKEN_UP: &str = "decision ticket taken up";
    /// A decision ticket that was taken up was put down: the ticket, its question, and the user's words for it.
    pub const DECISION_TICKET_PUT_DOWN: &str = "decision ticket put down";
    /// A decision ticket was closed: the ticket, its question, and the answer in the user's words.
    pub const DECISION_TICKET_CLOSED: &str = "decision ticket closed";
    /// A decision ticket of a chart was closed and its line could not be written on the chart: the ticket, its
    /// name, the chart's card, the line that was to be written, and why it was not.
    pub const CHART_LINE_NOT_WRITTEN: &str = "chart line not written";
    /// The Gate was asked, with the user's words, whether the chart that is open is finished: the chart's card,
    /// the user's words unchanged, whether it is finished, and what was left, as the names of its open decision
    /// tickets and the lines under what is not yet specified. The user's word is recorded here apart from whether
    /// the chart is finished.
    pub const CHART_FINISH_ASKED: &str = "chart finish asked";
    /// A piece of the Orc's own work was started by a PlayBook: the name the work goes by, what it is about, what
    /// must be settled, what it starts from, and the PlayBook with its version.
    pub const WORK_STARTED: &str = "work started";
    /// A line on the work's record for the Retro of that work to be handed: what it names, its cause, and the line
    /// itself, which holds these same words. Such as a check of a ticket that could not start (spec 07, A4). Nothing
    /// is marked or decided by it.
    pub const FOR_THE_RETRO: &str = "for the Retro";
    /// The Orc asked for a ticket or a plan to be withdrawn, and was given the list of what would go, with nothing
    /// withdrawn (spec 07, E1; the plan's decision 3): what was asked, and the list. Its number is what a call that
    /// withdraws after the list names as `shown`.
    pub const WITHDRAWAL_LISTED: &str = "withdrawal listed";
    /// Tickets were withdrawn: what was asked, the user's words unchanged, and the list of what went.
    pub const TICKETS_WITHDRAWN: &str = "tickets withdrawn";
    /// A ticket's words were changed on the user's word (spec 07, E2): the ticket, its words before and after, and
    /// the user's words unchanged.
    pub const TICKET_WORDS_CHANGED: &str = "ticket words changed";
    /// The Gate's start of a Runner failed after it had asked for the Runner, and wrote down that it did: the number
    /// of its own asking, the role, the ticket, and why. A ticket a Runner was being started on is then free again for
    /// its words to be changed (spec 07, E2).
    pub const RUNNER_NOT_STARTED: &str = "runner not started";
    /// A part's title was changed everywhere it is used, on the user's word (spec 07, D2): its card, the old title,
    /// the new one, the user's words unchanged, the cards changed, and the number of the map change it was made by.
    pub const PART_RENAMED: &str = "part renamed";
    /// A part was moved to sit inside a different part, on the user's word (spec 07, D3): its card, the part it was
    /// part of, the part it is now part of, and the user's words unchanged.
    pub const PART_MOVED: &str = "part moved";
    /// A part was removed, on the user's word (spec 07, D1): its card, the user's words unchanged, and the list of what
    /// went, as the try gave it: the parts, the stories, the ties, the files tied to no part, the connections and the
    /// journey links.
    pub const PART_REMOVED: &str = "part removed";
    /// The Orc asked what removing a part would take, and was given the try, with nothing removed (spec 07, D1): the
    /// part and what the try says would go. Its number is what a call that removes on the user's words names as
    /// `shown`.
    pub const PART_REMOVAL_TRIED: &str = "part removal tried";
    /// One named setting of the project was written on the user's words (spec 07): the setting, its old value, its
    /// new one, and the user's words unchanged.
    pub const SETTING_WRITTEN: &str = "setting written";
}

/// Who an entry is from, where it is not a Runner's session.
pub mod senders {
    pub const GATE: &str = "gate";
    pub const ORC: &str = "orc";
    pub const LANDING: &str = "landing";
    pub const TRACKER: &str = "tracker";
    pub const LIBRARY: &str = "library";
}

/// The states a ticket can be in, as the Tracker works them out from what Beads holds.
pub mod states {
    /// Written by a slicer and not yet approved as part of a plan. It cannot be built.
    pub const PROPOSED: &str = "proposed";
    /// Approved, and something it waits on has not landed.
    pub const BLOCKED: &str = "blocked";
    /// Approved, and nothing it waits on is still open.
    pub const READY: &str = "ready";
    /// A builder has been started on it.
    pub const BUILDING: &str = "building";
    /// Its work is on the integration branch.
    pub const LANDED: &str = "landed";
    /// Withdrawn. A state of its own beside the five above: the ticket is kept and frees nothing that waited on
    /// it, and it can be neither built nor landed.
    pub const WITHDRAWN: &str = "withdrawn";
}

/// Where a decision ticket stands, as the Tracker works it out from what Beads holds. It stands in exactly one of
/// these four ways, and none of them is a state of a ticket that builds: nothing is built from a decision ticket.
pub mod standings {
    /// Open, everything it waits on is closed, and it is not taken up.
    pub const CAN_BE_TAKEN_NOW: &str = "can be taken now";
    /// Open, and something it waits on is not closed yet.
    pub const WAITING: &str = "waiting";
    /// Taken up, so that nothing else takes it, and not settled.
    pub const TAKEN_UP: &str = "taken up";
    /// Closed, with its answer.
    pub const SETTLED: &str = "settled";
}

/// The types a decision ticket can be of. The first cut holds one.
pub mod decision_types {
    /// Settled by the user, with the Orc.
    pub const CONVERSATION: &str = "Conversation";
}

/// The label a proposed ticket carries in Beads.
pub const PROPOSED_LABEL: &str = "proposed";

/// The label a withdrawn ticket carries in Beads. It is the store's mark for `states::WITHDRAWN`: the issue stays
/// as it was beside it, neither closed nor removed.
pub const WITHDRAWN_LABEL: &str = "withdrawn";

/// The branch landed work is kept on until the user approves the final merge.
pub const INTEGRATION: &str = "cope/integration";

/// The words a session ends on where the agent host could not be launched for it, or ended before its session had
/// begun (spec 07, A2). The cause, in plain words, follows them.
pub const COULD_NOT_START: &str = "could not start";

/// The words a Runner is answered with when a command it asked the Gate to run went on past its time limit and was
/// ended, with everything it started (spec 07, A5). What the command had printed goes with them.
pub const RAN_PAST_ITS_LIMIT: &str = "ran past its limit";

/// The project's setting that holds the time limit of every command a Runner asks the Gate to run, in seconds
/// (spec 07, A5). Where it is absent the limit is 10 minutes.
pub const COMMAND_LIMIT: &str = "command_limit_secs";

/// The project's setting that says whether a Runner may reach the Internet, true or false (spec 07, B2). Off where it
/// is absent.
pub const INTERNET: &str = "internet";

/// The project's setting that names the one source folder, the standing source for a port, as a whole path (spec 07,
/// B10).
pub const SOURCE_FOLDER: &str = "source_folder";

/// The project's setting that holds the research limit of a Runner whose card says it holds, in seconds (spec 07,
/// B11).
pub const RESEARCH_LIMIT: &str = "research_limit_secs";

/// The project's setting that says what a research Runner does while the user's answer is awaited at its research
/// limit (spec 07, B11).
pub const WHILE_THE_ANSWER_IS_AWAITED: &str = "research_while_awaited";

/// The project's setting that holds the never-read list: places refused whatever the role (spec 07, B9).
pub const NEVER_READ: &str = "never_read";

/// The five settings of the second pass of fixes (spec 08, R11). None is on the list the Orc may write.
pub const PART_SIZE: &str = "part_size_bytes";
pub const LINE_CAP: &str = "line_cap_chars";
pub const ANSWER_CAP: &str = "answer_cap_chars";
pub const SEARCH_TIME_LIMIT: &str = "search_time_limit_ms";
pub const BUILD_FOLDERS: &str = "build_folders";

/// The project's settings the Orc may write on the user's words, and no others (spec 07, the plan's decision 2): the
/// six this spec names. Any other name is refused, so that the act cannot loosen the host program, the grants or the
/// allow lists.
pub const SETTINGS_THE_ORC_MAY_WRITE: [&str; 6] = [INTERNET, SOURCE_FOLDER, COMMAND_LIMIT, RESEARCH_LIMIT, WHILE_THE_ANSWER_IS_AWAITED, NEVER_READ];

/// The two words the user can give back to a step that waits on 'could not start' (spec 07, A2): the slot is started
/// afresh, or the step is dropped.
pub const START_IT_AGAIN: &str = "start it again";
pub const DROP_THE_STEP: &str = "drop the step";

/// The word the user can give back, beside 'drop the step', to a step that waits because a check of its ticket could
/// not start (spec 07, A4): the checks are run afresh on the same work, with no fix round spent.
pub const RUN_THE_CHECKS_AGAIN: &str = "run the checks again";

/// The outcome a step ends on when the user has dropped it (spec 07, A2).
pub const DROPPED: &str = "dropped";

/// The event stored when a step waits for the user's word, such as after a Runner of it could not start.
pub const STEP_WAITS: &str = "a step waits for the user's word";

/// The event stored when a Runner's session closes. The Orc's wait marks it handled by this name.
pub const RUNNER_ENDED: &str = "a Runner has ended";

/// Spec 07, B6: the key of a task, as the record holds it, that names the sessions whose reports, not yet screened,
/// the task was handed, as their screener. Empty for any other task.
pub const SCREENS: &str = "screens";

/// Spec 07, B6: the word a session that handed in a report routes on where its report's outcome is no word it may
/// route on: not a string, or the word a session with no report routes on. A session that handed in a report never
/// routes as having none.
pub const REPORTED_WITH_NO_OUTCOME: &str = "reported, with no outcome of its own";

/// Spec 07, B8: the type of the card a research report is kept as among the project's cards, a research record.
pub const RESEARCH_RECORD: &str = "Research record";

/// Spec 07, B8: the folder of the project's cards, from their root, that research record cards are kept in. Each is
/// named for the session whose report it keeps: for the Internet, the session that read the pages, not its screener.
pub const RESEARCH_RECORDS: &str = "research";

/// Spec 07, B6: the word a reply puts where a report, or a task holding one, was withheld because it is not yet
/// screened. Its words are never in the reply.
pub const WITHHELD_UNSCREENED: &str = "withheld unscreened";
