# sync — the memory in step on several machines

> written by the sync pass 2026-11-30 · reviewed by the owner: not yet

`sync` brings each repository of the memory folder in step with the person's own remote: it fetches, then does nothing, fast-forwards, sends, or brings the two sides together in one merge signed as Lorisse's. With `auto: on` the line `sync: auto` goes in the root's `config.yaml`; `plop` then syncs before it reads, and the writing call sends each filing after its commit. Called by `main.rs` for the tool, by `opening` for `plop`, by `shared/write.rs` after a writing tool, by `writing` for `undo`.
What it promises: `CONTRACT.md`. How that is checked: `VALIDATION.md`.

## The words

- **remote**: the place the person set for a repository's history (a GitHub repository, a folder on a disk); git's own setting.
- **in step**: this machine and the remote hold the same history.
- **twin**: a piece filed here and not yet sent whose number the other machine gave too; it is given the next free number here.
- **note**: a line `- YYYY-MM-DD: text` at the end of a memory's or a person's text, as `note` writes it.
- **automatic**: the line `sync: auto` in the root's `config.yaml`.
- **main branch**: the branch the remote names as its own; a session's own branch (the Claude app's cloud makes one per session) is synced with it, not with itself.

## The folder layout

```text
sync/
├── mod.rs       the tool, the repositories listed, auto written, what plop says, what undo refuses
├── steps.rs     one repository: its remote and branch, the fetch, a fast-forward or a send, the words
├── merge.rs     both sides moved: the files changed on both sorted, the twins renumbered, one merge
└── notes.rs     a memory or a person changed on both sides, brought together when nothing is guessed
```

## The flow

```text
sync ─▶ repositories ─▶ fetch ─▶ in step | fast-forward | send | merge ─▶ send ─▶ one line each
```

1. **sync ─▶ repositories**: the root, then each row of `config.yaml` that keeps its own history on this machine; a row not here is one line.
2. **fetch ─▶ …**: the branch is compared with the remote's as fetched: ahead, behind, or both. On a session's own branch, the remote's branch compared with is its main one.
3. **merge**: checked first, nothing written; then the twins renumbered in one commit, `git merge --no-commit`, the counters, the days' pages and the pieces both machines noted written, one commit by Lorisse. A failure at any point takes the merge and the renumbering back.
4. **send**: `git push` of the branch, to the remote's main branch from a session's own; a refusal is said, never an error. When the remote refuses its main branch, the send goes to the session's own and the line names it.

## The API

- **main.rs**: `call`; `script`, for the program started with `sync`.
- **opening**: `is_auto`, `run`, `state_line`, `arrived_paragraph`.
- **shared/write.rs**: `send_after`.
- **writing**: `undo_stops`.

```text
cargo build --offline -p lorisse
cargo test --offline -p lorisse --test sync
```

## Run by a script

The program started with the word `sync` (`lorisse sync`) does what the tool does with no argument, prints its answer and ends: no session, no protocol, the memory folder found as the tools find it. The exit code is 0 when every repository is in step or has nothing to sync (no remote, not under git, not on this machine); 1 when there is no memory folder, git is missing, a remote was not reached, a merge was given up or stopped, or what was to leave could not be sent. Started held (`LORISSE_SEE` set), it prints one sentence, syncs nothing and ends with 1.

So an agent can be started held, never syncing, and the script that started it sends what it filed once it has ended:

```text
LORISSE_MEMORY_FOLDER=/home/me/Lorisse lorisse sync || echo "not synced, tried again next time"
```

## Chosen, not promised

The choices of this build, for whoever works on the code. The contract does not promise them: another choice can be made later without the contract changing.
- Git runs through the store's `remote` door: one call at a time, 20 s at most a call, then stopped; `GIT_TERMINAL_PROMPT=0`, no standard input, `GIT_EDITOR=:`.
- The remote: the branch's own (`branch.<name>.remote`), else `origin`, else the first; the remote's branch of the same name. A send is `git push <remote> HEAD:refs/heads/<branch>`.
- The remote's main branch: `git symbolic-ref -q refs/remotes/<remote>/HEAD` when the clone has it, no program toward the remote; else, after the fetch, `git ls-remote --symref <remote> HEAD refs/heads/main` (the branch its `HEAD` names, else `main` when it is listed), under the same 20 s and no terminal; else `main` when `refs/remotes/<remote>/main` is there. `plop`'s count of what waits never asks the remote. Found and not the branch checked out: the branch synced with is the main one, its tracking ref fetched by name (`refs/heads/<main>:refs/remotes/<remote>/<main>`, no `+`) when the fetch did not bring it, and a send is `git push <remote> HEAD:refs/heads/<main>`, never forced. A send whose error says `[remote rejected]` (a hook, a protected branch) is sent again as `HEAD:refs/heads/<branch>`; a send refused as not a fast-forward is not sent and leaves at the next sync. Not found: the branch checked out, as before.
- After a refusal, each sync from that session tries the main branch again; until it is accepted, its pieces are counted as left and the refusal said again.
- A piece, when counted: a `.md` file under a folder the settings name as a layer, or under the inbox. Its repository of the memory: the row whose folder holds it, else the root's name.
- A twin: a piece added here whose number the other side's tree holds, or that its counters gave since the two sides parted. Its new number is one above the highest of both counters and of every number in both trees.
- Files changed on both sides: `ids.json` takes the highest value of each prefix; a day's page keeps the other's text, then this machine's lines not already there, and the later `updated:`; a memory or a person (the kinds `note` writes under) goes through `notes.rs`; every other file gives the merge up.
- A memory or a person changed on both sides (C-4.10), read as text against the common commit, never through git's own merge: its text is kept when it is the same on both sides; otherwise each side's text must be the common text followed by lines `- YYYY-MM-DD: text` only, and the result is the common text, then every such line of both, two identical lines one, sorted by date with a stable sort, this machine's first on the same date. The header is taken key by key (a key with its following indented or list lines): the same on both, or changed on one side only, takes that value; `updated:` changed on both takes the later; any other key changed differently on both, a line of the text changed or removed, or a result that no longer reads as a piece gives the merge up (C-4.4). The answer says `<number>: the notes of both machines kept.` when both added notes, `<number>: the changes of both machines kept.` otherwise.
- A piece that links to a renumbered twin and that the other side changed too is checked as it will be after the renumbering; it is brought together by the same rule, or the merge is given up.
- The commits of a sync carry `job: sync`: `sync(<new>): numbered anew, …` and `sync: in step with <remote>/<branch synced with>, from <id>`. Undo refuses them. The setting's commit is `sync: automatic, on the person's word`, `job: plugin`, which undo takes back.
- `plop` knows whether a repository has a remote by reading its `.git/config`, with no program started; it counts the changes not sent against the remote's branch as last fetched.
- Links to a twin are rewritten in the pieces of its own repository only.
- `plop` is declared as `sync` is: not read-only, not destructive, open world; with sync automatic it may merge.
