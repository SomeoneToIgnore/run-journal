---
name: Run Journal
overview: A crate over the `runvil` facade keeps every record and every full answer of a run in a Turso file, and a new process resumes that run by replaying the answers in their recorded order, with a command-line Host that proves it against a real model.
todos:
  - id: step1-journal
    content: "Step 1: the journal file, its schema, and the recorder that writes it"
    status: completed
  - id: step2-answers
    content: "Step 2: store the full answer of each model round and tool call, and rebuild it"
    status: completed
  - id: step3-replay
    content: "Step 3: replay in recorded order through the broker, the Packs, the timer, and the run's control"
    status: completed
  - id: step4-tests
    content: "Step 4: compare each resumed run with the same script run without a stop"
    status: completed
  - id: step5-command-line
    content: "Step 5: the `resumable` command-line Host and `run.sh`"
    status: completed
  - id: step6-seed
    content: "Step 6: pass the recorded seed back through the Harness, then compare records exactly"
    status: completed
  - id: step7-files
    content: "Step 7: keep a run's files across exits"
    status: cancelled
  - id: step8-catalog
    content: "Step 8: bind a resumed run to the model it began with"
    status: completed
  - id: step9-workshop
    content: "Step 9: resume Workshop conversations from the journal"
    status: completed
  - id: step10-home
    content: "Step 10: choose the crate's repository and name"
    status: cancelled
  - id: step11-tools
    content: "Step 11: real files and web pages for the command-line Host"
    status: completed
  - id: step12-stop
    content: "Step 12: stop a reply from the command line, and keep the run when a reply ends early"
    status: completed
  - id: step13-tool-files
    content: "Step 13: ask a replayed tool call's file operations again, at their turns"
    status: completed
  - id: step14-seed-upstream
    content: "Step 14: get `RunSetup::seed` into `cppalliance/runvil-harness`, then take the Harness from there"
    status: pending
isProject: false
---

# A run resumes from its journal

Today a run lives only as long as its process.
When the process ends, the Engine's state ends with it, the conversation included.
This plan keeps a journal of the run in a file and resumes the run from it in a new process.
Nothing is restored: the run starts again from its first line, and every answer it had comes back from the journal instead of from a model or a tool.
The Engine is deterministic for the same inputs, so the run reaches the state it had.

Steps 1 to 6, 8, and 11 to 13 are built and pass their checks.
Steps 9 and 14 are open, and steps 7 and 10 are dropped.

## Notes

- Repository: `/Users/someonetoignore/work/cppalliance/run-journal`, a Rust workspace of two crates.
  Every path in this plan is relative to its root, unless the text names another repository.
- Crates: `crates/run-journal` is the library, and `crates/resumable` is the command-line Host.
- The Harness: `runvil` and `harness-gateway-client` come from the branch `kb/run-seed` of the fork `SomeoneToIgnore/runvil-harness` (`Cargo.toml` lines 13 to 14), which `Cargo.lock` pins at `c6afe21e`.
  That branch is `cppalliance/runvil-harness` at `4425603e` with the one commit of step 6, and it is rebased onto that repository's `master` from time to time.
  A rebase leaves the commits that older `Cargo.lock` files pin off the branch, so those files resolve only where Cargo has fetched the commit before.
  Harness paths in this plan are relative to that repository, and their line numbers are at `db4cf1f4` unless the text names another commit.
- Toolchain: Rust 1.99 (`rust-toolchain.toml`), as the Harness pins.
- Build: `cargo build --workspace`.
- Tests: `cargo test --workspace`.
- Lint: `cargo clippy --workspace --all-targets`.
  The lint table follows the Harness's (`Cargo.toml` lines 22 to 42).
  It leaves out `missing_docs`, the three rustdoc lints, the three `disallowed_*` lints, and the three lints about unsafe code beside `unsafe_code`.
  It allows `missing_errors_doc` and `missing_panics_doc`, because the code has no doc comments.
- Format: `cargo fmt --all --check`.
- Run: `./run.sh [prompt.md] [journal.db]`.
  With no arguments it runs `prompts/agent.md` over `agent.db` in the root, with `~/Downloads` mounted read-only.
  `RUNVIL_FILES=<directory>` before the command mounts that directory instead, and an empty `RUNVIL_FILES` mounts none.
  Ctrl-C stops a reply, and the line `/draw` logs a number from `math.random`.
- The code has no comments, by its owner's rule.
  This plan holds the reasons.

## Terms

- A **record** is one effect, answer, or event, as the Harness hands it to a recorder (`crates/harness-internal/runner/src/recorder.rs` lines 80 to 107).
- The **journal** is the Turso file that holds every record of each run, in the order the Harness appended them.
- A **full answer** is everything needed to build the answer again.
  The Harness's own answer record is not: a model round that asked for tools keeps only the tool names (`crates/runvil-internal/runtime/src/execute/run/effect.rs` lines 568 to 578).
- A **resume** runs the prompt again in a new process over the journal of an unfinished run.
- The **replay** is the part of a resume that produces records the journal already holds.
- The **cursor** is the count of journal records the replay has produced again.
- An answer's **turn** is its position in the journal.
  The replay gives an answer back when the cursor reaches its turn.
- **Live** is everything after the replay: effects are performed, and records are appended.
- A replay **diverges** when the record it produces differs from the journal's record at the cursor.

## What a resume does

1. The Host opens the journal and asks for its unfinished run (`crates/run-journal/src/journal.rs` lines 30 to 35).
2. `Journal::resume` reads the run's records and builds a `Session` (lines 53 to 70).
3. The Host builds its `RunSetup` and its `Harness` through the session, which builds the `Host` itself (`crates/run-journal/src/session.rs` lines 33 to 61).
4. The Harness runs the prompt from its first line.
5. Each record the run produces is compared with the journal's record at the cursor (`session.rs` lines 205 to 246).
6. Each effect that has an answer in the journal gets that answer at its turn.
7. Each effect that has no answer in the journal waits for the replay to end, and then it is performed.
8. A difference stops the run with an error that names both records, and the journal stays as it was.
9. After the last journal record, the run is live and appends to the same run.

## Where each answer comes from

| The run asks for          | The Host's seam                      | On replay                                                             |
| ------------------------- | ------------------------------------ | --------------------------------------------------------------------- |
| A model round             | `InferenceBroker::chat`              | The stored completion (`crates/run-journal/src/broker.rs`)            |
| A tool call               | `Pack::call`                         | The stored output or error (`crates/run-journal/src/packs.rs`)        |
| A tool call's file access | `ToolFiles::request`                 | Asked again at its turn, performed again, and its answer compared     |
| A render of offered tools | `Pack::render`                       | The tools the journal's answer holds                                  |
| A timer                   | `Timer::sleep`                       | Returns at its turn, with no wait (`crates/run-journal/src/timer.rs`) |
| The run's start time      | `Timer::now`                         | The recorded start                                                    |
| An operator message       | `RunControl::send`                   | Sent again from its `inbox_message` event                             |
| A stop                    | `RunControl::stop_round`             | Raised again when a dropped effect's turn comes                       |
| A store operation         | None: the Harness performs it inline | Performed again, and its answer compared                              |

## What the journal stores

- `runs`: one row per run, with the prompt's name, the arguments, the selected model or the one the run's first live round was bound to, the seed, the start time, and how the run ended (`crates/run-journal/src/db.rs` lines 160 to 170).
- `records`: every record in append order, with its task, its position in the task, its kind, and its payload (lines 172 to 182).
- `records.answer`: the full answer of a model round or a tool call, beside its answer record (line 180).
- A run with no end time is unfinished, and only an unfinished run resumes.

## Decisions

- **A crate over the facade alone.**
  The library names `runvil` and no other Runvil crate.
  The facade leaves stepping to `runvil-engine` (`crates/runvil/src/lib.rs` lines 6 to 7), so the library cannot hand an `EffectAnswer` to a run.
  It answers at the seams a Host owns instead, which is the same answer one layer out.
- **Replay follows the journal's order, not each task's.**
  The Harness records in one order across tasks, and an answer that lands changes what the next step does.
  The replay releases one answer at a time, at its turn, so the records come out in the journal's order.
  This works because the loop takes every answer that is ready before it steps again (`crates/harness-internal/runner/src/effect_loop.rs` lines 405 to 410 and 827 to 832).
- **A call finds its effect record by what the call holds.**
  A model round carries its round id, which its effect record holds too.
  A tool call is paired by tool, arguments, and origin, oldest first.
  A render is paired by its section entry, and a timer by its seconds.
  The effect record is always appended before the call starts (`effect_loop.rs` lines 255 and 272).
- **Full answers are stored for model rounds and tool calls only.**
  A render's answer record holds its tools whole, and a timer's answer has no content.
  The full answer is written in the same insert as its answer record, so the two cannot part.
  A tool's full answer is kept only when it agrees with the answer record, so a wrong pairing never reaches the file (`crates/run-journal/src/answer.rs` lines 55 to 70).
- **Every replayed record is compared.**
  The comparison covers the kind, the task, the position, and the payload.
  It is the one defense against a changed prompt, a changed Pack, or a wrong pairing.
- **A replayed tool call asks for its recorded file operations again.**
  The Harness records each file operation of a tool call as a `Vfs` effect with its answer, while the call is in flight (`crates/harness-internal/runner/src/tool_files.rs` lines 1 to 14 at `4425603e`).
  A replayed call returns its stored answer without its Pack, so it asks itself, through `ToolContext::files`, for each operation that names its `ToolCall` effect, when the cursor reaches that operation's effect (`crates/run-journal/src/packs.rs` lines 70 to 83).
  The Harness performs each one again and records it, so the replay compares the operation and its answer, and the files that tools wrote in memory are back after the replay.
  An operation that the journal cannot read back fails the call at its turn, and the replay stops at that record.
- **A replayed file operation whose answer differs refuses the resume.**
  The run gets the journal's tool answer either way, so accepting the new answer would only change what the replay rebuilds in memory, and a rebuild that differs from the first run's is what the comparison exists to stop.
  The cost, by the owner's choice: a file that a run read, or a directory it listed, that changed since, keeps that run from resuming.
- **A resume runs on the seed the run began with, so records compare exactly.**
  The journal stores the seed the Harness drew, and `Session::setup` passes it back through `RunSetup::seed` (`crates/run-journal/src/session.rs` line 39).
  The guard nonce and the `math.random` draws derive from the seed, so the replay produces them as the first start did.
  Payloads compare as they are (`session.rs` lines 228 to 230).
- **A message is sent again when the cursor reaches its event.**
  An `inbox_message` on task `0` is always a message the Host sent, as the Harness's own plan says (`plan/2026-11-08-2-run-inbox-user-pack.plan.md` line 237).
  Messages that follow each other are sent together (`session.rs` lines 488 to 504).
- **A stop is inferred, not stored.**
  The Harness records no stop, only the dropped answers it causes.
  When a dropped effect's turn comes and the Harness has not dropped it, the replay raises a stop.
  A drop the Engine causes never reaches that point, because the Harness aborts the call before it polls it again (`effect_loop.rs` lines 416 to 421).
- **A run that ends during the replay stays open.**
  A Gateway that is down ends the run before its first step.
  The recorder refuses that end, so the journal keeps the run for a later resume (`session.rs` lines 187 to 203).
- **One journal, one unfinished run.**
  `Journal::unfinished` returns the latest run when it has no end.
  The command-line Host resumes it and refuses a prompt of another name.
- **Turso stays.**
  It is async, and Workshop's run log already uses the same version with the same features off (`runvil-workshop/Cargo.toml` lines 115 to 121).
  That manifest says the default features bring a C build; whether the rest of Turso builds native code is not checked.
- **One `Host` for each run.**
  The Packs sit on `Host`, so each run that a journal serves gets its own.
  The timer is part of `RunSetup`, which is one for each run too.
- **A resumed run selects the model it began with.**
  The Harness binds the selected model, or the first the broker lists when there is no selection (`crates/harness-internal/runner/src/harness.rs` lines 470 to 503 at `4425603e`).
  With no selection, the run's first live round writes its binding's id into `runs.model`, and a resume passes that id as `RunSetup::selected_model` (`crates/run-journal/src/session.rs` lines 217 to 231, `crates/run-journal/src/broker.rs` lines 46 to 53).
  The catalog itself is still read live, so the model's window and thinking mode are the broker's of now, and a broker that no longer lists the model refuses the resume at its first step, which leaves the run open.
  No record names the bound model, and `ModelInfo` has no serde form, so the journal keeps the id and nothing of the catalog.
- **The command-line Host forwards a line only while the run waits.**
  A line typed during the replay would arrive as a message the journal does not hold.
  When its input ends and the run waits, it exits and leaves the run open.
- **Ctrl-C stops the reply, and Ctrl-C again leaves the run.**
  While the run works, the first Ctrl-C calls `RunControl::stop_round`, which drops the round or the tool calls in flight and lets the run go on (`crates/resumable/src/main.rs` lines 117 to 128).
  A Ctrl-C during the replay, while the run waits, or after a stop that has not yet made the run wait exits with code 130 and leaves the run open.
  The Host raises no stop during the replay, because the journal would not hold it.
  The journal stores no stop: the dropped answer replays it.
  A line typed before the Ctrl-C waits in the Host, and it is sent when the run waits again.
- **The prompt catches the failure of a reply and logs its code.**
  A stop raises an error with the code `canceled` at `models.loop`, and the round cap raises one with the code `tool_loop_exhausted`.
  Uncaught, each ends the run, and a run that ended cannot resume.
  `prompts/agent.md` calls `models.loop` under `pcall`, as Workshop's chat prompt does (`runvil-workshop/crates/workshop/agents/agents/chat.md` line 52), and gives the error's code to `log` (lines 48 to 51).
  The screen shows each `log` line under `note> `, live and replayed (`crates/resumable/src/screen.rs` lines 77 to 83).
  The next message starts another `models.loop` call, with its own 24 rounds.
- **`/draw` in `prompts/agent.md` shows what `math.random` does to a resume.**
  The line `/draw` is not sent to the model: the prompt logs one number from `math.random` (lines 56 to 57).
  The Engine seeds the generator of each section VM from the run's seed, and a resume passes that seed back, so the replay logs the same number.
- **One real directory is mounted read-only at its own path.**
  The path the operator types, the path the model gives a tool, and the path on the disk are then one path.
  The rest of the run's files stay in memory, so a real path outside the directory reads as not found.
  Workshop's demo mounts are built the same way (`runvil-workshop/crates/workshop/server/src/agents/language_guide.rs` lines 62 to 65).
  The command-line Host passes the directory as the run's argument `root`, and `prompts/agent.md` declares that argument and reads it as `args.root` (lines 9 to 13 and 43).
  The Harness at `4425603e` has no `ui()` and no workspace roots.
- **The journal stores the mount's path, not its files.**
  The path is part of the run's arguments, which the journal stores with the run.
  A replayed tool answer comes from the journal, so the replay reads no real file and fetches no page.
  A resume whose `RUNVIL_FILES` gives other arguments is refused before the run starts (`crates/resumable/src/main.rs` lines 134 to 162).
- **The web Pack is a library Plugin.**
  `runvil-plugin-web` builds it, and the command-line Host loads it from `RUNVIL_PLUGINS` beside the std Plugin (`crates/resumable/src/main.rs` lines 236 to 247).
  The Host offers its Plugins the Gateway's search as the resource `runvil/web-search`, through `provide_gateway_resources`.
  A fetch leaves from the Plugin, inside the command-line Host's process, and a search goes through the Gateway.
- **`run.sh` gives a run real files and web pages by default.**
  With no prompt named, it runs `prompts/agent.md`.
  With `RUNVIL_FILES` not set, it mounts `~/Downloads` when that directory exists.
  A set `RUNVIL_FILES` is left as it is, and an empty one mounts nothing, as an empty `RUNVIL_PLUGINS` loads nothing.
  The command-line Host has no default of its own: it mounts only the directory that `RUNVIL_FILES` names.
  The limit on a mounted directory and `web/fetch` in one run is therefore the default case.
- **`prompts/agent.md` fetches the whole page when the article is thin.**
  `web/fetch` returns the main article of a page, and renders the whole page only when the article is under 100 bytes (`crates/plugin-web/src/response.rs` lines 15 and 162 at `db4cf1f4`; the code is now in `runvil-plugin-web`).
  For `https://github.com/SomeoneToIgnore` the article is 235 characters about one pinned repository, and the name and the place are only in the whole page.
  The prompt offers `web_fetch`, a tool in Lua that calls `web/fetch` (`prompts/agent.md` lines 14 to 35).
  It calls `web/fetch` again with `raw` when the first answer is an article that is not cut and has at most 2000 characters, its envelope included.
  The system message tells the model to ask for `raw` itself when a longer article lacks what it looks for, and not to repeat a call.
  The directory and this text are one system message, because a model's chat template can refuse a second one; that refusal is not checked.
  A failure of `web/fetch` returns to the model as untrusted text, as it does when the model calls the Pack's tool.
  An error that a Lua tool raises ends `models.loop` instead, and with it the reply (`decisions/tools-and-packs.md`, "A failing adhoc handler raises at `models.loop`").

## Limits

| Limit                                                               | Worst case                                                                                                     | What the operator sees                           | Checked            |
| ------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- | ------------------------------------------------ | ------------------ |
| Effects in flight at the exit are performed again                   | 10 tool calls, the default cap (`crates/harness-internal/runner/src/setup.rs` line 16), plus rounds and timers | A tool that is not idempotent runs twice         | Test, for a round  |
| A tool call in flight at the exit that had asked for files          | Its recorded operations are asked again, then the call runs again and asks for its own                         | An append to an in-memory file lands twice       | Reasoned           |
| A message or a stop that arrived in the same wake as an answer      | The replay orders them the other way                                                                           | The resume is refused, and the journal is intact | Reasoned           |
| Two calls alike in one round                                        | Paired by issue order                                                                                          | Each gets its own answer                         | Test               |
| The model a run began with, no longer listed                        | The Harness refuses the selection at the run's first step                                                      | The resume is refused, and the journal is intact | Test               |
| A run that exited before its first live model round                 | No model is written, so the resume binds the first model the broker lists then                                 | That run's first round may go to another model   | Reasoned           |
| A model served by another server than the Gateway                   | A selection names a Gateway model only, so no model is written                                                 | A resume binds the first model the broker lists  | Reasoned           |
| The write of the model fails while the records' writes succeed      | One connection serves both, so a failure of one write and not of the next is the worst case                    | A resume binds the first model the broker lists  | Reasoned           |
| The shell session of the bashkit Pack                               | The replay gives back the shell's answers and runs no command                                                  | The shell's state is gone                        | Reasoned           |
| The journal is read whole at a resume                               | Memory grows with the run                                                                                      | A slow start for a long run                      | Reasoned           |
| A mounted directory and `web/fetch` in one run, the default         | Text in a file or a page directs the model to put a file's content into a URL                                  | Any file under the mount can leave the machine   | Reasoned           |
| A real file that a tool read, changed since                         | The answer of the replayed operation differs, because a stat holds the time the file changed                   | The resume is refused, and the journal is intact | Seen in a real run |
| A directory that a tool listed, changed since                       | `~/Downloads`, the default of `run.sh`, after any download                                                     | The resume is refused, and the journal is intact | Reasoned           |
| A page that changed since it was fetched                            | The replay gives back the content the journal holds                                                            | The model works from the old content             | Reasoned           |
| A resume whose mount differs from the first start's                 | The run's arguments differ                                                                                     | The resume is refused, and the journal is intact | Seen in a real run |
| `RUNVIL_FILES` on Windows                                           | The resolved path does not start with `/`                                                                      | The start is refused with the reason             | Reasoned           |
| An article of at most 2000 characters                               | A second request, and a whole page of up to 40,000 characters in place of the article                          | A slower round: 60 s for 23,000 characters       | Seen in a real run |
| A longer article that lacks what the operator asked for             | The model must ask for `raw` itself: 3 of 3 runs did with the system message, and 1 of 3 without it            | A wrong answer, or a reply that ends at the cap  | Seen in a real run |
| A tool loop that does not converge                                  | 24 rounds, the default cap of one `models.loop` call                                                           | The reply ends with a note, and the run goes on  | Seen in a real run |
| A stop that finds no effect in flight                               | The Harness lowers the stop, and the reply goes on                                                             | The next Ctrl-C exits and leaves the run open    | Reasoned           |
| A prompt that does not catch the stop                               | The dropped call's error ends the run canceled                                                                 | The run ends, and the next start is a new run    | Reasoned           |
| A run with no model bound, offline or over a broker that lists none | `models.get` raises, inside the `pcall` of `prompts/agent.md`                                                  | Each reply ends early with `lua_runtime`         | Seen in a real run |
| More than 1024 `log` lines in one run                               | The Engine refuses the next `log` call, and the prompt drops that note                                         | A draw or an early end shows no note             | Reasoned           |
| Other header lines from `web/fetch`                                 | The Lua tool finds no `extraction: readability` line                                                           | No second fetch, as before the Lua tool          | Reasoned           |
| A line half typed when other output or the prompt is printed        | The terminal does not echo the first half again                                                                | The two halves are on two rows, live only        | Seen in a real run |
| A reply with a line that starts with a role                         | Any line after the first of any reply; the text is printed as the model gave it                                | That line reads as another role's                | Reasoned           |

## Steps

### Step 1, done: the journal file and its recorder

- `crates/run-journal/src/db.rs` holds the schema and the statements.
- `crates/run-journal/src/journal.rs` opens the file, finds the unfinished run, reads a run's records, and starts or resumes a session.
- `crates/run-journal/src/recorder.rs` is the `RunRecorder`.
  It begins a row for a new run, hands back the old run's id for a resume, and closes the run at its end.
- Covered by `a_finished_run_is_closed_and_the_next_start_is_a_new_run` (`crates/run-journal/tests/it/resume.rs` line 307).

### Step 2, done: full answers

- `crates/run-journal/src/answer.rs` turns a completion, a tool output, or an error into JSON and back.
- A completion keeps its model, finish reason, reasoning text, reply or tool calls with ids and arguments, metrics, and diagnostics.
- An error keeps its code, message, prose, location, and facts.
- Covered by `two_calls_alike_and_a_failed_round_each_get_their_own_answer_back` (line 51), which holds a failed round, reasoning text, and a float that a plain parser reads back wrong.

### Step 3, done: replay

- `crates/run-journal/src/session.rs` holds the cursor, the pairing, and the comparison.
- `broker.rs`, `packs.rs`, and `timer.rs` in the same folder wrap the Host's broker, each Pack's factory, and the timer.
  Each wrapper claims its effect's record and gives the claim to `Shared::answer` (`session.rs` lines 320 to 353).
  That one function waits for a stored answer's turn, raises the stop for a dropped answer, and holds a live effect until the replay ends.
  It takes the live effect as a function, so a replayed effect never calls the Host's broker, Pack, or timer.
  A render keeps its own match, because an answer it cannot read is rendered again at its turn (`packs.rs` lines 91 to 104).
- `Session::setup` wraps the timer, and `Session::harness` builds the `Host` over the wrapped Packs, parses the launch's prompt, and keeps the run's control, which the replay needs for messages and stops.
  The session hands out no `Host`, so a Host cannot build a `Harness` over those Packs that the replay does not control.
- Covered by the tests of step 4.

### Step 4, done: each resume against an uninterrupted run

Each test runs one script twice.
The first run goes from start to end in one process with no journal.
The second run stops part way, and a new session resumes it.
The journal must then hold the same records as the first run, and the resumed run's model requests must equal the first run's.

- A conversation with a tool call (line 9).
- Two calls alike in one round, and a failed round (line 51).
- A resume under another prompt, which must stop at record 5 with both records named (line 91).
- A resume that cannot list models, which must leave the run open (line 134).
- A round in flight at the exit, with a message sent before the run started (line 165).
- A stopped round (line 190).
- A message that steered a round (line 230).
- Two tasks, a timer that fires, a timer that is canceled, and the store (line 268).
- A run that finishes (line 307).
- A round in flight in another task, which must wait for the replay to end (line 331).

### Step 5, done: the command-line Host and `run.sh`

- `crates/resumable/src/main.rs` resumes the journal's unfinished run or starts a new one, and reads the operator's lines from its input.
- `crates/resumable/src/screen.rs` prints each message, reply, tool result, and `log` line under its role, replayed or live: `user> `, `assistant> `, `tool> ` with the tool's alias, and `note> `.
  When the input and the output are both a terminal, it prints `user> ` as a prompt when the run waits, and the terminal's own echo completes the line.
  A line typed before the run waits is printed again under `user> ` when the run takes it.
  In every other case the whole line is printed when its message arrives, so a replay and a pipe show the same text as a terminal.
  Output that arrives while the prompt is open ends the prompt's row first, and the prompt is printed again after it.
- `RUNVIL_GATEWAY_URL` and `RUNVIL_GATEWAY_API_KEY` name the Gateway, `RUNNER_MODEL` selects a model, and `RUNVIL_PLUGINS` names a directory of library Plugins.
- `run.sh` fills those from the Workshop checkout beside this repository.
  It asks `runvil-gateway diagnostics` first and stops when no Gateway runs, because `--print-url` with no Gateway becomes one and never returns.

### Step 6, done: the recorded seed

- On `kb/run-seed`, commit `c6afe21e`, `RunSetup` has a field and a setter `seed`, and `Harness::run` uses that seed instead of drawing one (`crates/harness-internal/runner/src/harness.rs`).
  The change is not in `cppalliance/runvil-harness` yet, so `Cargo.toml` takes the Harness from that branch of the fork.
  It updates `crates/runvil/public-api.txt` and `decisions/harness-and-host.md` too.
- `Journal::resume` reads the seed from `runs.seed`, and `Session::setup` passes it back (`crates/run-journal/src/session.rs` line 39).
- `normalize.rs` is removed, and the replay compares payloads as they are.
- Covered by `a_resumed_run_guards_tool_output_with_the_nonce_it_began_with` (`crates/run-journal/tests/it/resume.rs` line 371) and, in the Harness, by `a_run_given_a_seed_begins_with_that_seed`.

### Step 7, dropped: the run's files

- Step 13 asks a replayed tool call's file operations again, and the store's operations were performed again already, so the replay rebuilds the files that a run wrote in memory.
- A run directory that outlived the process would take each replayed write a second time: an append would land twice, and a replace would find its anchor gone.
- The shell session of the bashkit Pack stays out of scope.

### Step 8, done: the model a run began with

- The plan was to store the catalog and hand it back from `InferenceBroker::models` on a resume.
  That needs a serde form of `ModelInfo`, and it binds a model that the broker may no longer serve, which the first live round would find out.
- `JournalBroker::chat` hands each live round's binding to `Shared::bind`, which writes its id into `runs.model` once, when the run has no selection and the id is a Gateway model's (`crates/run-journal/src/db.rs` lines 112 to 115).
- A resume reads `runs.model` as `Launch::model`, which `Session::setup` already passes as `selected_model`.
- No record names the bound model: a `Chat` effect holds the role's alias, and an `assistant_reply` event holds the name the server gave its reply.
- Covered by `a_resumed_run_keeps_the_model_it_began_with_or_stays_open` (`crates/run-journal/tests/it/resume.rs` line 402): a resume whose broker lists another model first sends its live round to the first one's model, and a resume whose broker lists only the other model is refused and leaves the journal as it was.

### Step 9, done: Workshop

The request: an unfinished Workshop conversation outlives a relaunch of Workshop, and the operator goes on with it where it stopped.
The closest behavior Workshop has is the reattach after a socket drops: `{"type":"attach","session":"..."}` replays the conversation's frame log from the top.
Workshop paths below are relative to `runvil-workshop` at `12cbd07a`.

What Workshop does today:

- The server builds one `Host` at startup and hands it to the run of every conversation (`crates/workshop/server/src/agents.rs` lines 189 to 205 and 366).
- Each run records into the run log, `harness/runs.db` under the state directory (lines 93 and 402), and nothing reads it back: `agents.rs` is the one user of the crate outside it (`crates/workshop/run-log/README.md` line 3).
- A conversation lives in an in-memory table under a fresh id (`crates/workshop/agents/src/table.rs` lines 49 to 51).
- The UI holds that id in its agent panel alone: closing the panel ends the session, and no file of `crates/workshop/ui/src` uses `localStorage`.
- A launch with no usable Gateway is refused before the agent is read (`agents.rs` lines 436 to 439).
- Workshop takes the Harness from `cppalliance/runvil-harness` at `a4c98668` (`Cargo.toml` lines 28 to 30).

What comes before the code:

- One build holds one source of the Harness, because two sources make two `runvil` crates whose types do not meet.
  So Workshop takes `runvil`, `harness-gateway-client`, and `plugin-mcp` from `kb/run-seed` of the fork, as this crate does, and this crate from `SomeoneToIgnore/run-journal` as a git dependency.
- From `a4c98668`, the branch is two commits on: `4425603e`, which recombines modules and leaves the facade's listing as it was, and the seed's `c6afe21e`, which adds the two lines of `RunSetup::seed`.
  `harness-gateway-client` and `plugin-mcp` change in `4425603e`, and Workshop is not built against the branch yet.
- Step 14 and the crate's home do not block this: when the seed merges, Workshop and this crate move back to `cppalliance/runvil-harness` together.

The design:

- **One journal for each conversation.**
  A conversation's journal is `harness/conversations/<id>.db` under the state directory, so its id outlives the process.
  A journal keeps one unfinished run, as this crate does now, and no two conversations share one.
- **A `Host` for each conversation, over Packs that load once.**
  At startup the server inserts the mcp Plugin and the Plugin directory into one registry and keeps its entries and its reports.
  Each conversation gets a new registry with a copy of each entry: the same `PackInfo`, which is `Copy`, the same factory behind its `Arc`, or the same reason of an unavailable Pack, since `runvil::Error` is `Clone`.
  `Session::harness` wraps those Packs and builds the conversation's `Host`, so no library opens twice and each MCP server keeps one connection.
- **The setup is the journal's, with Workshop's parts on top.**
  `Session::setup` gives the recorder, the broker, and the timer, the conversation's tee goes over that recorder, and the filesystem, the user, and the streaming callback are Workshop's own, as in `resumable` (`crates/resumable/src/main.rs` lines 58 to 70).
  A replayed record passes through the tee, so the conversation's frame log is built again, and a UI that attaches sees the transcript as it does after a reattach.
- **The server lists the unfinished conversations and resumes one on request.**
  The frame with the agent list carries each unfinished conversation that holds a first message, newest first, with its agent and that message as its title, those that run in this process included.
  The server reads a journal for the list again only when one of its files changed.
  A new frame, `{"type":"resume","session":"..."}`, opens that conversation from its journal and runs it, and a resume of a conversation that already runs attaches to it.
  A resume with no usable Gateway is refused, as a launch is.
- **The agent pane offers them through two commands.**
  A new panel still starts a new chat.
  Resume Conversation... opens a panel that shows the agent menu with the unfinished conversations, and choosing one sends `resume` in place of `launch`.
  Continue Last Conversation opens a panel that resumes the newest one.
  A resume of a conversation another tab holds reveals that tab instead of opening a second one.
  The server holds each message sent during the replay and hands it to the run once `Session::replayed` resolves, because one delivered during the replay would land among the recorded messages the replay delivers.
- **A tab keeps its conversation across relaunches.**
  A panel keeps its conversation's id in its layout params, and a restored panel resumes that conversation when the server lists it, or starts a new chat when it does not.
  A workspace with no file keeps its layout in the user state's `ephemeral_layout` key, so its tabs come back too; an open workspace file keeps its own.
- **The journal takes the place of the run log for agent runs.**
  Nothing reads the run log, and a tee of both would write each replayed record into it a second time, under a new run.
- **Closing a conversation leaves its run open.**
  The close stops the run in the process and ends no run in the journal, so the conversation stays in the list and resumes later.
  Closing a tab sends `{"type":"close"}`, which releases that socket's hold on the conversation, and the run stops once no socket holds it, so a tab closed in one client never stops the conversation another client still shows.
- **A journal stays 30 days after its last record, and the server deletes older ones when it reads the list.**

The order:

1. Workshop on `kb/run-seed` of the fork, with this crate as its git dependency.
2. The journal of each conversation and the `Host` of each conversation, with no change to the wire; a server test launches a conversation, drops the server, and resumes it.
3. The `resume` frame and the list, with tests of the wire.
4. The UI.

Costs:

- Each conversation builds a `Host`: one registry of copied entries and one table of Packs, and no library is opened again; not measured.
- A journal file stays for each conversation until its run ends.
- Every limit of this crate applies, the refusal of a resume after a read file changed among them.

Where the design follows other harnesses:

- Claude Code keeps one transcript for each session, `--continue` reopens the newest, `--resume` opens a picker, and a transcript stays 30 days by default (`cleanupPeriodDays`).
- Codex CLI keeps one rollout file for each session, `codex resume` opens a picker, `--last` reopens the newest, and a session stays until it is deleted.
- OpenHands keeps the events of each conversation in its own directory, `--resume` lists the recent ones by their first message, and a resume replays the events.
- So one log for each conversation is both its history and what it resumes from, an exited conversation resumes, and the operator picks it or continues the newest.
- Temporal's replay runs the workflow's code again and takes each recorded result of outside work, file I/O among it, from the history.
  The store's operations are the run's own state, so performing them again matches it.
  A tool's operation on a real file is performed again and compared instead, because the facade gives a Host no seam to answer it; that is where this design departs from Temporal.

### Step 10, dropped: the crate's home

- The crate stays in `SomeoneToIgnore/run-journal`, and Workshop takes it as a git dependency, as Codex keeps its session files in a crate of their own.
- Its name must not start with `runvil-` or `harness-`, which mean the Engine and the Harness.
- The Harness holds no database, so the crate is a Host's library wherever it lands.

### Step 11, done: real files and web pages

- `RUNVIL_FILES` names one directory.
  `crates/resumable/src/main.rs` resolves it, mounts it read-only at its resolved path over the in-memory root, and passes the path as the run's argument `root` (lines 157 to 162 and 200 to 224).
- The same file loads the library Plugins of `RUNVIL_PLUGINS`, the std and web Plugins among them, and offers them the Gateway's search (lines 236 to 247).
  With no Gateway named, the web Pack still loads; what its search answers then is not checked.
- `prompts/agent.md` offers `std/read`, `std/dir`, `std/grep`, and `web_fetch`, its tool in Lua over `web/fetch`, and names the directory in its system message.
  It offers no `web/search`, because the Gateway answers a search only when its `gateway.toml` has `[tools.web_search]`.
- `run.sh` makes `RUNVIL_FILES` absolute before it changes directory.
- `run.sh` runs `prompts/agent.md` when no prompt is named (line 12), and mounts `~/Downloads` when `RUNVIL_FILES` is not set and that directory exists (lines 31 to 33).
- `prompts/files.md` is removed.
  It offered the whole std Pack, which adds to the three tools of `prompts/agent.md` only the four that answer "not implemented".
- `prompts/chat.md` is removed.
  Its loop was the last four lines of `prompts/agent.md` then, and no code or test read it.
  The one prompt left declares `std` and `web`, so a run of it needs both Packs.
- Covered by `a_mounted_directory_is_read_only_at_its_own_path` (`crates/resumable/src/main.rs` line 315).
  The library is unchanged.

### Step 12, done: stop a reply, and keep the run when a reply ends early

- `crates/resumable/src/main.rs` takes Ctrl-C through `tokio::signal`, a feature of `tokio` that brings `signal-hook-registry` into `Cargo.lock`.
  The first Ctrl-C while the run works stops the round, and any other Ctrl-C leaves the run (lines 117 to 128).
- `crates/resumable/src/screen.rs` shows each `log` line under `note> ` (lines 77 to 83).
- `prompts/agent.md` calls `models.loop` under `pcall`, logs the code of a reply that ended early, and logs a draw for the line `/draw` (lines 42 to 53).
- The screen and the Ctrl-C path have no test in the crate.
  The two tests of `screen.rs` are removed: they sent the screen events that the tests built themselves, and one of them also wrote the terminal's echo into the output it then compared.
  So they checked the screen against its own picture of the Harness and of a terminal, and a run at a pseudo-terminal checks it against both.
  This step does not change the library.

### Step 13, done: a tool call's file operations

- From the Harness at `5d9c7bf8`, each file operation of a tool call is a `Vfs` effect with its answer, recorded while the call is in flight.
  A replayed call returned its stored answer and asked for nothing, so the replay waited at the first such record for ever.
  Every resume of a run that called `std/read`, `std/dir`, or `std/grep` hung, from commit `e6f16dd` to this step.
- `Session::new` maps each `ToolCall` effect of the journal to the `Vfs` effects that name it as their `call` (`crates/run-journal/src/session.rs` lines 92 to 112).
- `Shared::claim_call` hands back those effects' turns and operations with the claim (lines 282 to 297), and `JournalPack::call` asks for each one at its turn, before a stored, a dropped, or a live answer alike (`crates/run-journal/src/packs.rs` lines 70 to 83).
- `crates/run-journal/src/vfs.rs` reads an operation back from the record form that the Harness defines in `crates/runvil-internal/runtime/src/execute/run/vfs_record.rs` at `79515462`, which `crates/runvil-internal/runtime/src/execute/run.rs` holds from `4425603e`.
- Covered by every scenario with a tool call, because the desk's tool asks whether a file exists (`crates/run-journal/tests/it/support.rs` line 425), and by `every_recorded_operation_reads_back_as_the_one_the_tool_asked_for` in `vfs.rs`.

### Step 14, open: the seed upstream

- Open a pull request of `kb/run-seed` to `cppalliance/runvil-harness`.
- When it merges, take `runvil` and `harness-gateway-client` from that repository at the merge commit, and drop the fork.
- Until then, `kb/run-seed` is rebased onto `master`, and `cargo update -p runvil -p harness-gateway-client` follows each rebase.

## Out of scope

- The shell session of the bashkit Pack.
- Steering from the command line: a line typed while the run works waits for the run's next wait.
- More than one unfinished run in a journal.
- Trimming or compacting a journal.
- Writes to real files, and more than one mounted directory.

## What the build found

- The facade has no stepping items, so "replay just replays `EffectAnswer`" holds one layer out, at the Host's seams.
- The Harness at `4425603e` still has no way to take a seed back (`crates/harness-internal/runner/src/harness.rs` line 413 at that commit), though `RunMeta::seed` says a replay passes it back (`crates/harness-internal/runner/src/recorder.rs` line 171 at that commit).
  Step 6 adds one on `kb/run-seed`.
- `HostBuilder::build` adds the two built-in Packs after every Plugin step, so a registry that a Host fills holds no built-in Pack (`crates/harness-internal/runner/src/host.rs` lines 251 to 253 at `4425603e`).
- Each Pack of a library Plugin holds its Plugin, so a `PluginReport` that a Host drops unloads nothing (`crates/harness-internal/plugin-loader/src/lib.rs` lines 19 to 22 at `4425603e`).
- From `4425603e`, `RunSetup::selected_model` is a `ModelId`, so `Session::setup` builds a Gateway id from `Launch::model` and refuses a name that is not one; `insert_plugin_dir` returns its report, with an unreadable directory as one of its failures.
- `ui()` and `RunSetup::workspace_roots` are removed (commit `e208ac7b`), and the web Pack moved to `runvil-plugin-web` (commit `e5e489a0`).
- A render that fails is answered `Dropped` (commit `ef6cd8ba`), and that answer holds no `Render`, so the replay renders it again at its turn, as it does an answer it cannot read.
- The Plugin contract is 0.7 from commit `ebf4a6d3`, and the std, web, and bashkit Plugins and Workshop moved to it on 2026-11-27, so a Plugin built for 0.6 does not load.
- A `Vfs` effect of a tool call names the call's `ToolCall` effect by its id, as `{"Vfs":{"call":7,"op":{...}}}`, and its answer holds a receipt, not the outcome (`crates/runvil-internal/runtime/src/execute/run/vfs_record.rs` lines 1 to 22 at `79515462`).
- `std/read` stats the file before it reads it, and the receipt of a stat holds the times the file was made and changed, so a write to a file that a run read refuses its resume, even when it restores the text.
- The std Plugin at `f1541bf` writes: `std/write` made `/draft.md` in memory.
- The Harness records no stop, so a replay can only infer one.
- With no model selected, the Harness binds the first model the broker lists (`crates/harness-internal/runner/src/environment.rs` lines 37 to 39).
- `runvil-gateway --print-url` with no Gateway running starts one on the operator's state directory and never returns.
- The std Plugin that Workshop pins answers `Write`, `StrReplace`, `Delete`, and `Glob` with "not implemented" (`runvil-plugin-std` at `782ad23e`, `crates/plugin-std/src/pack.rs` lines 97 to 102), so a prompt can list, read, and search, and cannot write.
- The Gateway answers `POST /v1/tools/web_search` with 404 and "tool not configured: web_search" until its `gateway.toml` has `[tools.web_search]`.
- A refused link is named by its path below the mount, as in "/link.txt escapes the mounted root", not by the path the model gave.
- `web/fetch` keeps any article of 100 bytes or more, however small a part of the page it is: 235 of 12,466 characters for a GitHub profile, and 176 of 19,127 for the front page of `lobste.rs`.
- The whole-page rendering of `web/fetch` includes the text of `script` and `style` elements: 23,325 characters for that profile, with the name at character 9,921, against 12,466 without them, with the name at character 17.
  A scratch program measured both over `htmd` 0.5.6 and `readabilityrs` 0.1.4, the versions in `Cargo.lock`.
- `tools.call` in Lua raises an invalid argument of `web/fetch` as a table with `kind`, `code`, and `message`, and returns a refused scheme or a 404 as text.
- `sys.when` is text such as `2026-11-18T15:17:21.578Z`, so a prompt takes its digits to seed `math.randomseed`.
- A terminal discards the output it has not yet shown when it takes Ctrl-C, so a script at a pseudo-terminal reads the screen before it sends the key.
