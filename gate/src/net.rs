//! An agent pattern read as a net, to find out before it is ever run whether work put through it can get stuck.
//!
//! A pattern is small enough to try every way through it. A state is which slots are working, how many rounds
//! are left on each counted way back, and which slots have run. From each state, every combination of what the
//! working slots might return is tried, and the move the engine would take for it is taken. What this proves of a
//! pattern, or says is wrong with it:
//!
//! 1. Whatever comes back, there is a move for it.
//! 2. It always ends: nothing can go round for ever, because every way back takes from a count.
//! 3. Every slot can be reached, and every move can be taken.
//! 4. A slot that works in another's worktree, or is given what another returned, starts after that other has run.
//! 5. It ends only in the outcomes it says it can end in.
//!
//! The moves are chosen exactly as `engine::decide` chooses them: the first that comes after the slots that have
//! just finished, whose conditions hold, and whose count is not used up.

use crate::gate::strings;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// What a slot returned, when it is none of the words the pattern names for it.
pub const OTHER: &str = "anything else";
/// How many rounds each count is given for the reading. Two is enough to see a way back taken, taken again, and
/// then refused; a larger setting only repeats the middle.
const ROUNDS: u64 = 2;

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct State {
    working: BTreeSet<String>,
    left: BTreeMap<String, u64>,
    ran: BTreeSet<String>,
    /// The slots to be screened that have handed in a report no slot that screens it has been started on since.
    owed: BTreeSet<String>,
}

/// What a slot returned when it handed in no report: then there is nothing of it to screen.
pub const NO_REPORT: &str = "no report";

/// What reading a pattern as a net found.
pub struct Reading {
    pub problems: Vec<String>,
    /// How many states work can be in.
    pub states: usize,
    /// Every outcome it can end in.
    pub ends: BTreeSet<String>,
    /// The most moves any piece of work can take before it ends, where it always ends.
    pub longest: Option<usize>,
}

impl Reading {
    /// One line a person can read.
    pub fn said(&self) -> String {
        if self.problems.is_empty() {
            format!("sound. {} states; it ends as {}; at most {} moves", self.states, self.ends.iter().cloned().collect::<Vec<_>>().join(", "), self.longest.unwrap_or(0))
        } else {
            self.problems.join("; ")
        }
    }
}

fn set(v: &Value) -> BTreeSet<String> {
    strings(v).into_iter().collect()
}

fn and(names: &BTreeSet<String>) -> String {
    names.iter().cloned().collect::<Vec<_>>().join(" and ")
}

/// What is wrong with a pattern for the roles that fill its slots, as the PlayBook's cards are now: a slot whose
/// role's card names a tool of the Claude program's own is handed no other slot's report (the Orc's decision 50), so
/// it may be given what no other slot returned, and no move may resume it, which hands it what others returned.
/// Read again each time a pattern is taken, since a card may change while the pattern does not.
pub fn shut_in(playbook: &std::path::Path, def: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    for (slot, d) in def["slots"].as_object().into_iter().flatten() {
        let Some(role) = d["role"].as_str() else { continue };
        let Ok(card) = crate::playbook::load(playbook, role) else { continue };
        if card.program_tools.is_empty() {
            continue;
        }
        let tools = card.program_tools.join(" and ");
        let given = strings(&d["given"]);
        if !given.is_empty() {
            problems.push(format!("the slot {slot} is filled by {role}, whose card names the Claude program's own {tools}, and it is given what {} returned. A Runner given such a tool is handed no other slot's report", given.join(" and ")));
        }
        if def["moves"].as_array().into_iter().flatten().any(|m| m["resume"] == slot.as_str()) {
            problems.push(format!("the slot {slot} is filled by {role}, whose card names the Claude program's own {tools}, and a move resumes it with what other slots returned. A Runner given such a tool is handed no other slot's report"));
        }
    }
    problems
}

/// Read a pattern as a net. It is assumed to be well formed: `engine::check` says first whether it is.
pub fn read(def: &Value) -> Reading {
    walk(def, &BTreeMap::new()).0
}

/// Spec 07, B6: the ways through a pattern on which what a slot to be screened returned is not screened first.
/// `screened` holds each such slot with the slots that screen it. On every way on after it has handed in a report, a
/// slot that screens it must be started before the step ends or starts, or resumes, any slot that does not. A slot
/// started beside its screener is not started after it. The pattern is assumed to be well formed.
pub fn unscreened_ways(def: &Value, screened: &BTreeMap<String, BTreeSet<String>>) -> Vec<String> {
    walk(def, screened).1
}

fn walk(def: &Value, screened: &BTreeMap<String, BTreeSet<String>>) -> (Reading, Vec<String>) {
    let slots: Vec<String> = def["slots"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    let moves = def["moves"].as_array().cloned().unwrap_or_default();
    // What each slot may return, as far as the pattern can tell one return from another: the words it names for
    // that slot, and anything else. A slot that lists its outcomes returns only those.
    let words: HashMap<String, Vec<String>> = slots.iter().map(|slot| {
        let listed = strings(&def["slots"][slot]["outcomes"]);
        let mut w: BTreeSet<String> = moves.iter().filter_map(|m| m["if"][slot].as_str().map(String::from)).collect();
        if listed.is_empty() {
            w.insert(OTHER.to_string());
        } else {
            w = listed.into_iter().collect();
        }
        (slot.clone(), w.into_iter().collect())
    }).collect();
    // What a slot needs to have run before it: the one whose worktree it works in, those whose returns it is
    // given, and for an action, the slots it acts on.
    let needs = |slot: &str| -> BTreeSet<String> {
        let d = &def["slots"][slot];
        let mut n: BTreeSet<String> = strings(&d["given"]).into_iter().collect();
        n.extend(d["in_worktree_of"].as_str().map(String::from));
        if d["action"].is_string() {
            n.extend(d.as_object().into_iter().flatten().filter(|(k, _)| !["action", "outcomes"].contains(&k.as_str())).filter_map(|(_, v)| v.as_str().map(String::from)).filter(|s| slots.contains(s)));
        }
        n
    };

    let mut problems: BTreeSet<String> = BTreeSet::new();
    let mut unscreened: BTreeSet<String> = BTreeSet::new();
    let first = State { working: set(&def["start"]), left: def["counts"].as_object().into_iter().flatten().map(|(k, _)| (k.clone(), ROUNDS)).collect(), ran: BTreeSet::new(), owed: BTreeSet::new() };
    let mut seen: Vec<State> = vec![first.clone()];
    let mut edges: HashMap<usize, BTreeSet<usize>> = HashMap::new();
    let mut ends: BTreeSet<String> = BTreeSet::new();
    let mut taken: BTreeSet<usize> = BTreeSet::new();
    let mut open_end = false;
    let mut at = 0;
    while at < seen.len() {
        let s = seen[at].clone();
        // A slot starts after what it needs has run.
        for slot in &s.working {
            let missing: BTreeSet<String> = needs(slot).difference(&s.ran).cloned().collect();
            if !missing.is_empty() {
                problems.insert(format!("the slot {slot} can be started before {} {} run, which it needs", and(&missing), if missing.len() == 1 { "has" } else { "have" }));
            }
        }
        let ran: BTreeSet<String> = s.ran.union(&s.working).cloned().collect();
        // Every combination of what the working slots might return.
        let order: Vec<&String> = s.working.iter().collect();
        let mut combos: Vec<Vec<(&String, &String)>> = vec![Vec::new()];
        for slot in &order {
            combos = combos.into_iter().flat_map(|c| words[*slot].iter().map(move |w| { let mut c = c.clone(); c.push((*slot, w)); c })).collect();
        }
        for combo in combos {
            let came: HashMap<&String, &String> = combo.iter().cloned().collect();
            let fits = |m: &Value| {
                set(&m["after"]) == s.working
                    && m["if"].as_object().is_none_or(|o| o.iter().all(|(slot, want)| came.get(slot).map(|w| w.as_str()) == want.as_str()))
                    && m["taking"].as_str().is_none_or(|c| s.left.get(c).copied().unwrap_or(0) > 0)
            };
            let Some((i, m)) = moves.iter().enumerate().find(|(_, m)| fits(m)) else {
                let case = combo.iter().map(|(slot, w)| format!("{slot} returns {w}")).collect::<Vec<_>>().join(" and ");
                let spent: Vec<&String> = s.left.iter().filter(|(_, n)| **n == 0).map(|(c, _)| c).collect();
                problems.insert(format!("when {case}{}, there is no move, and the work would be stuck", if spent.is_empty() { String::new() } else { format!(", with no {} left", spent.iter().map(|c| c.as_str()).collect::<Vec<_>>().join(" or ")) }));
                continue;
            };
            taken.insert(i);
            // What is to be screened and has not been: what was owed before, and the reports just handed in.
            let mut owed = s.owed.clone();
            owed.extend(s.working.iter().filter(|w| screened.contains_key(*w) && came.get(w).is_some_and(|word| word.as_str() != NO_REPORT)).cloned());
            let case = combo.iter().map(|(slot, w)| format!("{slot} returns {w}")).collect::<Vec<_>>().join(" and ");
            let starts: BTreeSet<String> = match m["resume"].as_str() {
                Some(slot) => BTreeSet::from([slot.to_string()]),
                None => set(&m["start"]),
            };
            for o in &owed {
                let by = &screened[o];
                let first = by.iter().cloned().collect::<Vec<_>>().join(" or ");
                if starts.is_empty() {
                    unscreened.insert(format!("when {case}, move {} ends the step before what {o} returned is screened: on every way on after {o} has handed in its report, a slot that screens it, {first}, is started first", i + 1));
                }
                for other in starts.iter().filter(|x| !by.contains(*x)) {
                    unscreened.insert(format!("when {case}, move {} starts {other} before what {o} returned is screened: on every way on after {o} has handed in its report, a slot that screens it, {first}, is started first", i + 1));
                }
            }
            owed.retain(|o| !starts.iter().any(|x| screened[o].contains(x)));
            let next = if let Some(slot) = m["resume"].as_str() {
                if !ran.contains(slot) {
                    problems.insert(format!("move {} resumes {slot}, which has not run by then", i + 1));
                }
                let mut left = s.left.clone();
                if let Some(c) = m["taking"].as_str() {
                    *left.get_mut(c).unwrap() -= 1;
                }
                State { working: BTreeSet::from([slot.to_string()]), left, ran: ran.clone(), owed }
            } else if !m["start"].is_null() {
                let mut left = s.left.clone();
                if let Some(c) = m["taking"].as_str() {
                    *left.get_mut(c).unwrap() -= 1;
                }
                State { working: set(&m["start"]), left, ran: ran.clone(), owed }
            } else {
                match (m["end"].as_str(), m["end_as"].as_str()) {
                    (Some(outcome), _) => { ends.insert(outcome.to_string()); }
                    (None, Some(slot)) => match came.get(&slot.to_string()).map(|w| w.as_str()) {
                        Some(OTHER) | None => open_end = true,
                        Some(word) => { ends.insert(word.to_string()); }
                    },
                    _ => {}
                }
                continue;
            };
            let to = seen.iter().position(|x| *x == next).unwrap_or_else(|| { seen.push(next); seen.len() - 1 });
            edges.entry(at).or_default().insert(to);
        }
        at += 1;
    }

    // It always ends: no state can lead back to itself. A way back that takes from a count cannot, since the
    // count is part of the state and only goes down.
    fn longest(at: usize, edges: &HashMap<usize, BTreeSet<usize>>, on_path: &mut Vec<usize>, known: &mut HashMap<usize, usize>) -> Result<usize, Vec<usize>> {
        if let Some(n) = known.get(&at) {
            return Ok(*n);
        }
        if let Some(from) = on_path.iter().position(|x| *x == at) {
            return Err(on_path[from..].to_vec());
        }
        on_path.push(at);
        let mut most = 0;
        for to in edges.get(&at).into_iter().flatten() {
            most = most.max(longest(*to, edges, on_path, known)?);
        }
        on_path.pop();
        known.insert(at, most + 1);
        Ok(most + 1)
    }
    let longest = match longest(0, &edges, &mut Vec::new(), &mut HashMap::new()) {
        Ok(n) => Some(n),
        Err(round) => {
            let through: BTreeSet<String> = round.iter().flat_map(|i| seen[*i].working.iter().cloned()).collect();
            problems.insert(format!("the work can go round for ever through {}: no count is taken on the way back", and(&through)));
            None
        }
    };

    let reached: BTreeSet<String> = seen.iter().flat_map(|s| s.working.iter().cloned()).collect();
    for slot in slots.iter().filter(|s| !reached.contains(*s)) {
        problems.insert(format!("the slot {slot} is never started"));
    }
    for i in (0..moves.len()).filter(|i| !taken.contains(i)) {
        problems.insert(format!("move {} can never be taken: an earlier move always fits first, or nothing leads to it", i + 1));
    }
    if let Some(listed) = def["outcomes"].as_array() {
        // `failed` is where the engine ends a step it could not carry on, in any pattern. `could not start` is where
        // it holds a step one of whose Runners could not start, in any pattern, without the pattern naming it.
        let listed: BTreeSet<String> = listed.iter().filter_map(|v| v.as_str().map(String::from)).collect();
        for outcome in ends.difference(&listed) {
            problems.insert(format!("it can end as {outcome:?}, which is not among the outcomes it lists"));
        }
        if !open_end {
            for outcome in listed.difference(&ends).filter(|o| o.as_str() != "failed" && o.as_str() != crate::names::COULD_NOT_START) {
                problems.insert(format!("it lists the outcome {outcome:?}, and nothing leads to it"));
            }
        }
    }
    if open_end {
        ends.insert("whatever a slot returned".to_string());
    }
    (Reading { problems: problems.into_iter().collect(), states: seen.len(), ends, longest }, unscreened.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn build() -> Value {
        json!({
            "slots": {
                "builder": { "role": "builder" },
                "checker": { "role": "checker", "in_worktree_of": "builder" },
                "reviewer": { "role": "ticket-reviewer", "in_worktree_of": "builder" },
                "land": { "action": "land", "maker": "builder", "checker": "checker", "reviewer": "reviewer", "outcomes": ["landed", "refused"] },
            },
            "counts": { "fix rounds": "fix_rounds" },
            "start": ["builder"],
            "moves": [
                { "after": ["builder"], "if": { "builder": "done" }, "start": ["checker", "reviewer"] },
                { "after": ["builder"], "end": "stopped" },
                { "after": ["checker", "reviewer"], "start": ["land"] },
                { "after": ["land"], "if": { "land": "landed" }, "end": "landed" },
                { "after": ["land"], "taking": "fix rounds", "resume": "builder", "with": ["checker", "reviewer"], "telling": "raw results" },
                { "after": ["land"], "end": "rounds used up" },
            ],
            "outcomes": ["landed", "stopped", "rounds used up", "failed"],
        })
    }

    fn found(change: &dyn Fn(&mut Value)) -> String {
        let mut d = build();
        change(&mut d);
        read(&d).problems.join(" | ")
    }

    #[test]
    fn the_build_pattern_is_sound_and_its_size_is_known() {
        let r = read(&build());
        assert_eq!(r.problems, Vec::<String>::new());
        assert_eq!(r.ends.iter().cloned().collect::<Vec<_>>(), ["landed", "rounds used up", "stopped"]);
        // Three trips round, each of three states, with two fix rounds: 9 states, and 9 moves at the most.
        assert_eq!((r.states, r.longest), (9, Some(9)));
        assert!(r.said().starts_with("sound."));
    }

    #[test]
    fn a_return_with_no_move_is_named_with_the_case_that_reaches_it() {
        let said = found(&|d| { d["moves"].as_array_mut().unwrap().remove(1); });
        assert!(said.contains("when builder returns anything else, there is no move, and the work would be stuck"), "{said}");
        let said = found(&|d| { d["moves"].as_array_mut().unwrap().pop(); });
        assert!(said.contains("when land returns refused, with no fix rounds left, there is no move"), "{said}");
    }

    #[test]
    fn a_way_back_that_takes_from_no_count_can_go_round_for_ever() {
        let said = found(&|d| { d["moves"][4].as_object_mut().unwrap().remove("taking"); });
        assert!(said.contains("the work can go round for ever through builder and checker and land and reviewer"), "{said}");
        // And then the move after it can never be taken, which is said too.
        assert!(said.contains("move 6 can never be taken"), "{said}");
    }

    #[test]
    fn a_slot_nothing_starts_and_a_move_nothing_reaches_are_found() {
        let said = found(&|d| d["slots"]["spare"] = json!({ "role": "spare" }));
        assert!(said.contains("the slot spare is never started"), "{said}");
        let said = found(&|d| d["moves"].as_array_mut().unwrap().insert(0, json!({ "after": ["builder"], "end": "stopped" })));
        assert!(said.contains("move 2 can never be taken") && said.contains("the slot checker is never started"), "{said}");
    }

    #[test]
    fn a_slot_started_before_what_it_needs_is_found() {
        let said = found(&|d| d["start"] = json!(["builder", "checker"]));
        assert!(said.contains("the slot checker can be started before builder has run"), "{said}");
        // Landing started beside the two it acts on, and so before either has returned.
        let said = found(&|d| { d["moves"][0]["start"] = json!(["checker", "land", "reviewer"]); d["moves"][2]["after"] = json!(["checker", "land", "reviewer"]); d["moves"][2]["start"] = json!(["land"]); });
        assert!(said.contains("the slot land can be started before checker and reviewer have run"), "{said}");
    }

    #[test]
    fn the_outcomes_it_lists_are_the_ones_it_can_end_in() {
        let said = found(&|d| d["outcomes"] = json!(["landed", "stopped", "failed"]));
        assert!(said.contains(r#"it can end as "rounds used up", which is not among the outcomes it lists"#), "{said}");
        let said = found(&|d| d["outcomes"] = json!(["landed", "stopped", "rounds used up", "abandoned", "failed"]));
        assert!(said.contains(r#"it lists the outcome "abandoned", and nothing leads to it"#), "{said}");
    }

    #[test]
    fn a_pattern_that_ends_in_what_a_slot_returned_is_read_as_open_ended() {
        let d = json!({
            "slots": {
                "planner": { "role": "slicer" },
                "critic": { "role": "plan-critic", "given": ["planner"], "not_given": ["the planner's reasoning", "what the planner read on the way"] },
                "amender": { "role": "plan-amender", "given": ["planner", "critic"], "not_given": ["the planner's session", "the planner's reasoning", "what the planner read on the way"] },
                "narrow-checker": { "role": "amendment-checker", "given": ["critic", "amender"], "not_given": ["the plan as it stood before the amendment", "the planner's reasoning, or the amender's", "what either read on the way"] },
            },
            "start": ["planner"],
            "moves": [
                { "after": ["planner"], "if": { "planner": "sliced" }, "start": ["critic"] },
                { "after": ["planner"], "end_as": "planner" },
                { "after": ["critic"], "if": { "critic": "no objections" }, "end": "agreed" },
                { "after": ["critic"], "start": ["amender"] },
                { "after": ["amender"], "if": { "amender": "amended" }, "start": ["narrow-checker"] },
                { "after": ["amender"], "end_as": "amender" },
                { "after": ["narrow-checker"], "if": { "narrow-checker": "every objection met" }, "end": "agreed" },
                { "after": ["narrow-checker"], "end": "not agreed" },
            ],
            "outcomes": ["agreed", "not agreed", "not ready", "failed"],
        });
        let r = read(&d);
        assert_eq!(r.problems, Vec::<String>::new());
        assert!(r.ends.contains("agreed") && r.ends.contains("not agreed") && r.ends.contains("whatever a slot returned"));
        assert_eq!(r.longest, Some(4), "planner, critic, amender, narrow checker, and no way back");
    }
}
