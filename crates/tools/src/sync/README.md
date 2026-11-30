# sync — the memory in step on several machines

> written by the sync pass 2026-11-30 · reviewed by the owner: not yet

`sync` brings each repository of the memory folder in step with the person's own remote: it fetches, then does nothing, fast-forwards, sends, or brings the two sides together in one merge signed as Lorisse's. With `auto: on` the line `sync: auto` goes in the root's `config.yaml`; `plop` then syncs before it reads, and the writing call sends each filing after its commit. Called by `main.rs` for the tool, by `opening` for `plop`, by `shared/write.rs` after a writing tool, by `writing` for `undo`.
What it promises: `CONTRACT.md`. How that is checked: `VALIDATION.md`.

## The words

- **remote**: the place the person set for a repository's history (a GitHub repository, a folder on a disk); git's own setting.
- **in step**: this machine and the remote hold the same history.
- **twin**: a piece filed here and not yet sent whose number the other machine gave too; it is given the next free number here.
- **automatic**: the line `sync: auto` in the root's `config.yaml`.

## The folder layout

```text
sync/
├── mod.rs       the tool, the repositories listed, auto written, what plop says, what undo refuses
├── steps.rs     one repository: its remote and branch, the fetch, a fast-forward or a send, the words
└── merge.rs     both sides moved: the files changed on both sorted, the twins renumbered, one merge
```

## The flow

```text
sync ─▶ repositories ─▶ fetch ─▶ in step | fast-forward | send | merge ─▶ send ─▶ one line each
```

1. **sync ─▶ repositories**: the root, then each row of `config.yaml` that keeps its own history on this machine; a row not here is one line.
2. **fetch ─▶ …**: the branch is compared with the remote's as fetched: ahead, behind, or both.
3. **merge**: checked first, nothing written; then the twins renumbered in one commit, `git merge --no-commit`, the counters and the days' pages written, one commit by Lorisse.
4. **send**: `git push` of the branch; a refusal is said, never an error.

## The API

- **main.rs**: `call`.
- **opening**: `is_auto`, `run`, `state_line`, `arrived_paragraph`.
- **shared/write.rs**: `send_after`.
- **writing**: `undo_stops`.

```text
cargo build --offline -p lorisse
cargo test --offline -p lorisse --test sync
```

## Chosen, not promised

The choices of this build, for whoever works on the code. The contract does not promise them: another choice can be made later without the contract changing.
- Git runs through the store's `remote` door: one call at a time, 20 s at most a call, then stopped; `GIT_TERMINAL_PROMPT=0`, no standard input, `GIT_EDITOR=:`.
- The remote: the branch's own (`branch.<name>.remote`), else `origin`, else the first; the remote's branch of the same name. A send is `git push <remote> HEAD:refs/heads/<branch>`.
- A piece, when counted: a `.md` file under a folder the settings name as a layer, or under the inbox. Its repository of the memory: the row whose folder holds it, else the root's name.
- A twin: a piece added here whose number the other side's tree holds, or that its counters gave since the two sides parted. Its new number is one above the highest of both counters and of every number in both trees.
- Files changed on both sides: `ids.json` takes the highest value of each prefix; a day's page keeps the other's text, then this machine's lines not already there, and the later `updated:`; every other file gives the merge up.
- The commits of a sync carry `job: sync`: `sync(<new>): numbered anew, …` and `sync: in step with <remote>/<branch>, from <id>`. Undo refuses them. The setting's commit is `sync: automatic, on the person's word`, `job: plugin`, which undo takes back.
- `plop` knows whether a repository has a remote by reading its `.git/config`, with no program started; it counts the changes not sent against the remote's branch as last fetched.
- Links to a twin are rewritten in the pieces of its own repository only.
- `plop` is declared as `sync` is: not read-only, not destructive, open world; with sync automatic it may merge.
