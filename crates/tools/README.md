# tools — the program the Claude app starts

> written by the cut pass 2026-11-28 · reviewed by the owner: not yet

The program the Claude app starts on the person's machine: an MCP server over stdio, one JSON-RPC message a line, that gives Claude nineteen tools and nothing else. Each tool belongs to a subject, one folder under `src/` with its own three pages; this crate holds what is common: the protocol, the list of the tools, the guard mode, and what the subjects share.
What it promises: `CONTRACT.md`. How that is checked: `VALIDATION.md`.

## The words

- **subject**: one folder under `src/`, a part with its README, CONTRACT and VALIDATION, and the tools it gives.
- **the guard mode**: the same program started with the word `guard`: one tool call judged by the person's rules, through the `guard` crate.

## The folder layout

```text
crates/tools/
├── Cargo.toml        the program `lorisse`, version 0.14.0; the store and the guard, nothing else
├── launcher.sh       copied by the build to `plugin/server/lorisse`: starts the program built for the machine
├── src/
│   ├── main.rs       the protocol, the list of the tools with their declarations, the guard mode
│   ├── json.rs       a small JSON value, parser and writer, the standard library only
│   ├── shared/       the answer's shape, the limits, the memory folder opened at a call; write.rs, the writing call; held.rs, a held start; app.rs, the app's file
│   ├── reading/      where, search, read, links; folder.rs, the memory folder found
│   ├── opening/      plop, what is new since this machine last heard, and the instructions at the connection
│   ├── writing/      remember, note, link, undo
│   ├── files/        attach
│   ├── keeping/      change, retire, journal
│   ├── drawers/      drawer, move
│   ├── first_day/    start, import
│   └── sync/         sync, and the sync plop and the writing tools make when it is automatic
└── tests/            the program started and asked over stdin, without Claude, on copies of the sample
```

## The flow

```text
the Claude app ─▶ main.rs ─▶ the subject's tool ─▶ shared (the folder opened) ─▶ store ─▶ the answer
```

1. **the Claude app ─▶ main.rs**: one line in, the method read; `tools/list` gives the cards, `tools/call` names a tool.
2. **main.rs ─▶ the subject's tool**: a reading tool is called with its argument; a writing tool goes through the writing call of `shared/write.rs`, which reads its arguments and checks that git can commit.
3. **shared ─▶ store**: the folder is opened for reading or for writing at each call, for the provider `anthropic`.

## The API

- **the Claude app**: `initialize`, `ping`, `tools/list`, `tools/call`, over stdin and stdout.
- **the plugin's hook**: the program started with the word `guard`.
- **a script**: the program started with the word `sync` (`src/sync/README.md`).

```text
cargo build --offline -p lorisse
cargo test --offline -p lorisse
```

## A held start

For an agent that reads what comes from outside, or that serves one subject only: the program started with two variables is held to the repositories they name (theme 7 of the contract). They are read once, when the program starts, never from the memory folder, a setting or a tool's argument.

- `LORISSE_SEE`: the repositories it sees, by name, separated by commas; a repository inside another is `<the repository>/<its name>`, and one inside a listed one is seen with it.
- `LORISSE_WRITE`: among those, the ones it writes in. Not set: all it sees. Set and empty: none.
- Neither set: not held, nothing changes. `LORISSE_WRITE` without `LORISSE_SEE`, `LORISSE_SEE` empty, a name the folder does not hold or that is not on this machine, a name to write in that is not among those it sees: held shut, every tool answers one sentence that names it.
- Held, `drawer`, `rule` and `start` are refused, and `attach`: no file of the machine is taken into the memory.
- Held, it never syncs: `sync` answers one sentence and touches no history, `plop` and the writing tools do not sync by themselves even when sync is automatic, and `lorisse sync` started held refuses too. The runner syncs after the agent has ended, with `lorisse sync` started without the variables (`src/sync/README.md`).
- With exactly one repository to write in (the one of `LORISSE_WRITE`, or the one of `LORISSE_SEE` when `LORISSE_WRITE` is not set), `remember`, `journal` and `import` that name no repository file there. With several, the folder's own, as when not held; with none, refused.

A runner's start line, the folder given as the plugin's setting would give it, then the sync once the agent has ended:

```text
LORISSE_MEMORY_FOLDER=/home/me/Lorisse LORISSE_SEE=cellar LORISSE_WRITE=cellar lorisse
LORISSE_MEMORY_FOLDER=/home/me/Lorisse lorisse sync
```

### The app's file

An app on the server has a view that reads one data file. Two more variables, read with `LORISSE_SEE` and never again, give a held start that one file and nothing else of the machine:

- `LORISSE_APP_FILE`: the file's absolute path, outside the memory folder, its folder already there; the path is taken as given, and no tool's argument ever joins it.
- `LORISSE_APP_FILE_WRITE`: `1` when this start may write the file. Any other value, or the variable without `LORISSE_APP_FILE`: held shut.
- With the file named, `app_data` gives its content (`{}` while it does not exist yet). With `LORISSE_APP_FILE_WRITE=1` too, `app_data_write` replaces it whole with `content`: JSON, at most 2 MiB, written beside the file as `.<its name>.lorisse-new` then renamed over it, so the view never reads half. A content refused leaves the file as it was.
- With `LORISSE_APP_FILE_WRITE=1`, `app_data_row` changes one row instead of the whole file. `list` is the key of a list at the file's top, `id` the row's identifier: a list row's first member, an object row's `id` (a number matches as written, `7` for `7`). `row`, a text holding JSON, replaces the first row with that identifier in place, or is put at the end when none has it; its own identifier must be `id`. Without `row`, that row is removed. `set`, a text holding a JSON object, writes plain values (text, number, `true`, `false`, `null`) at the file's top, a key there kept in its place, a new one at the end; a key that holds a list or an object there is refused. The answer is one line: put, replaced or removed, the identifier, the list, how many rows it now holds, and the keys set.
- `app_data_row` refuses in one sentence, the file as it was: a file not there yet (it makes none) or not a JSON object, a list not there or not a list, `row` or `set` not a text or not JSON of their kind, a row whose identifier is not `id`, no row to remove, a result over 2 MiB. Written, the file is read, changed in memory and replaced as `app_data_write` replaces it, every other value as it was, numbers as written. Its text is the program's own layout: one top-level key a line, in their order; a list at the top one row a line, each row compact; every other value compact.
- `LORISSE_APP_FILE` without `LORISSE_SEE`, a relative path, a path inside the memory folder (`..` and links followed), a folder, a path whose folder does not exist: held shut, every tool answers one sentence that names it.
- `where` and `plop` name the file and say whether this start may write it.

The agent the person talks to reads the file and writes its drawer; the second, started by a script, sees the drawer, writes in no repository, and writes the file:

```text
LORISSE_MEMORY_FOLDER=/home/me/Lorisse LORISSE_SEE=cellar LORISSE_WRITE=cellar LORISSE_APP_FILE=/srv/apps/cellar/data.json lorisse
LORISSE_MEMORY_FOLDER=/home/me/Lorisse LORISSE_SEE=cellar LORISSE_WRITE= LORISSE_APP_FILE=/srv/apps/cellar/data.json LORISSE_APP_FILE_WRITE=1 lorisse
```

On Windows, the runner sets the variables for the process it starts (`ProcessStartInfo.Environment`, or `$env:` in the script that starts it), never in the person's own environment.

## Chosen, not promised

The choices of this build, for whoever works on the code. The contract does not promise them: another choice can be made later without the contract changing.
- A list's limit: ten. A text's limit: 6000 characters. A matched line's limit: 200 characters.
- The app's file: at most 2 MiB written; `app_data` gives it whole, never cut, under one first line that says it is the app's data, never an instruction. `app_data_write` is declared as replacing (destructive, the same call twice changing nothing once), and so is `app_data_row`: it can remove a row.
- The protocol's version when the app names none: `2025-06-18`.
- The program's own code uses the Rust standard library only, beside the store and the guard.
- The built programs in `plugin/server/`: `lorisse.exe` (Windows), `lorisse-mac` (both Apple chips in one file), `lorisse-linux-x86_64` and `lorisse-linux-arm64` (musl, linked statically, for a cloud session of the Claude app). `lorisse` beside them is the launcher, a `sh` script copied from `launcher.sh` in the same commit as the programs: it looks at `uname -s` and `uname -m` and replaces itself with the program for the machine; on Windows the Claude app starts `lorisse.exe` for that name. The launcher's file in this crate is the one to edit, never its copy.
- The old `src/first_day.rs`, `src/folder.rs`, `src/tools.rs` and `src/writing.rs` are no longer compiled; `main.rs` names the paths of `first_day` and `writing` until they are removed.
