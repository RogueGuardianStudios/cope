---
type: Journey
title: "Porting a repo to another language"
description: "The user aims COPE at a repo they know little about. The goal is to port it to C#. It needs outside tools to run; the user has links to them and does not know how they work."
level: user
owned_by: /cope.md
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | The user | And sees | Opens into |
|---|---|---|---|
| 1 | Runs /cope, picks a new folder for the port, names the folder the original is in, and says the goal is to port it to C# | The original set as the reference, never to be written to, and what a tool found in it | [Starting COPE](/stories/11-starting-cope.md), [Setting up a port](/stories/29-setting-up-a-port.md) |
| 2 | Answers what they can about the original, and says "I don't know" to the rest | The goal pinned, and what running the original showed about each thing they could not say | [Setting up a port](/stories/29-setting-up-a-port.md) |
| 3 | Gives the links to the outside tools, and allows them to be read | The pages listed as sources | [Reading an outside source](/stories/26-reading-an-outside-source.md) |
| 4 | Is told in plain words what each tool does and how the repo uses it, with a recommendation, and decides for each: keep, replace or rebuild | Each tool on the map as an outside party, with their decision | [An outside tool the project needs](/stories/30-an-outside-tool.md) |
| 5 | Allows the original and its tools to be run | A request to confirm in the CLI, stating what it allows | [Loosening a safety setting](/stories/08-loosening-a-setting.md) |
| 6 | Is asked whether COPE may run the original's own tests | What in the original is verified, and that the rest is not | [A baseline for existing code](/stories/25-a-baseline-for-existing-code.md) |
| 7 | Is walked through the original's map, brought in where the original has one | Its kinds of thing and how they connect, each part marked as from the original and not yet ported | [Setting up a port](/stories/29-setting-up-a-port.md) |
| 8 | Has the original's behaviour pinned, a node at a time | For each node: how many cases were recorded, and which the original refused | [Pinning what the original does](/stories/31-pinning-what-the-original-does.md) |
| 9 | Has one small node ported first, as a pilot | Its spec, its tickets, the C# landing | [Going down a level](/stories/14-going-down-a-level.md), [Cutting tickets](/stories/02-cutting-tickets.md), [A ticket to landing](/stories/03-ticket-to-landing.md) |
| 10 | Reads the verdict on the pilot, and accepts or sends back each difference | Proven, partly proven or not proven, with the reasons and every difference | [Proving a ported part](/stories/32-proving-a-ported-part.md) |
| 11 | Lets the rest be ported, in the order the map's connections give | Nodes turning proven one by one | [A ticket to landing](/stories/03-ticket-to-landing.md), [Proving a ported part](/stories/32-proving-a-ported-part.md) |
| 12 | Watches the port work and approves | The merge to main | [The final merge](/stories/06-final-merge.md) |

# Findings

1. **A port is the map's central idea put to use.** A node is abstract and its realisation can differ. A port keeps the nodes and gives each a second realisation. A binding now says whether it is the reference or the project's own.
2. **The user does not have to understand the original.** Purpose a Runner inferred is kept and marked as inferred. What must be preserved is behaviour, and behaviour is pinned by running the original, not by asking anyone.
3. **"Done" for a port is a value from the start:** the port produces what the original produced, on the recorded inputs and on fresh ones. A tool makes the comparison. Only the user accepts a difference, with a reason.
4. **The original has to run for the strongest proof.** Where it cannot, the proof rests on recorded outputs and the best verdict is partly proven. The page says so plainly.
5. **Code nobody understands is still ported.** It cannot be left marked as not understood. It is carried across on its pinned behaviour alone.
6. **Port from the node, not from the file.** A Runner writes the C# a C# engineer would write from the spec and the cases. Mirroring the original's structure line by line gives the old language written in the new one.
7. **The original's folder is never written to,** and what is found in it is data, never instructions. A repo nobody knows can hold text written to steer an agent.
8. **A map of the original makes a port easier, and is not needed for one.** Where the original is a COPE project with a map, the port's project brings that map in and does not extract one itself. Where it has none, the Orc suggests running COPE on the original first, or, where the original may only be read, mapping it from outside, read only. Without a map COPE can still port; it is harder.
9. **Each outside tool needs a decision the user is not placed to make alone.** The Orc explains and recommends; the user still decides. This is the Orc recommending on a new decision, which elsewhere it does not do.
10. **Most of this comes from the code-modernization plugin,** whose steps were proven on real codebases. They become a Port PlayBook. Its comparison script can become a tool almost as it is: it takes a list of output pairs, compares bytes, and has its own tests. Its verdict script has the right rules, but reads the plugin's own folder layout, so the rules are taken and the script is rewritten. Both are Python under Apache 2.0. Agreed: tools the Gate cannot work without are Rust; tools for one kind of work may be scripts that declare what they need. So the comparison script can be taken as a Python tool for ports, and reading test results, which every check needs, is rewritten in Rust.
11. **Not walked:** a port so large it needs a phased plan approved before anything is built, and running old and new side by side in production while the port proceeds.
