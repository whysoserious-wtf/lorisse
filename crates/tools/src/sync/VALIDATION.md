# sync — validation

> written by the sync pass 2026-11-30 · reviewed by the owner: not yet

Human file; format: `docs/contract_spec.md`.

This part is validated two ways:

- **By the gate**: `sync` and `plop` are asked directly, without Claude, on two clones of one remote made from the sample, the remote a folder beside them, never the network. Promise by promise, it is in the table at the end.
- **By hand**: the steps below, in the Claude panel of VS Code, on two copies of the sample that share one remote: what only a person can see, Claude syncing by itself and saying what came.

## Before you start

1. In a terminal at the repository root, run `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/verify.ps1`.
   - See: its last line, `green`.
2. In the terminal, run `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/walk_sync.ps1`.
   - See: its last line, `sample ready: target/walk-sync`.
3. Open `target/walk-sync/here` in one VS Code window and `target/walk-sync/there` in another, each with the Claude panel.
   - See: two windows, each on its own copy.

## Two machines, one memory

- [ ] **H-1** You say yes once, and the memory syncs by itself from then on.
  It proves C-4.6: you choose once, in plain words, and never think of it again.
  1. In the window on `here`, type "plop".
     - See: "Sync: not automatic; nothing waits to be sent.", and Lorisse offering to make it automatic.
  2. Answer "yes".
     - See: "Sync is automatic now: the line "sync: auto" is written in config.yaml".

- [ ] **H-2** What the other machine filed is there when you open Lorisse.
  It proves C-4.1 and C-4.6: you never pull, you just find it.
  1. In the window on `there`, type "Remember that the gutter was cleaned in October, then sync my memory".
     - See: "- home: nothing arrived, 1 piece left."
  2. In a new conversation on `here`, type "plop".
     - See: "From another machine, in home: 1 piece arrived (1 in home).", and the gutter among the memories filed last.

- [ ] **H-3** The same number filed on both machines is given a new one, without a question.
  It proves C-4.2: two machines that both filed something never fight over a number.
  1. On `here`, type "Remember that the fence was painted in May".
     - See: a line that says it is filed, with its number.
  2. On `there`, type "Remember that the shed was painted green, then sync my memory".
     - See: the line that says the shed's number here is now the next one, because the other machine had filed one with that number.

- [ ] **H-4** The same memory changed on both machines is never guessed.
  It proves C-4.4: Lorisse never chooses between two versions of yours.
  1. On `there`, type "Change M-0002: a new valve was fitted".
     - See: a line that says M-0002 is changed.
  2. On `here`, type "Change M-0002: nothing to repair".
     - See: a line that says M-0002 is changed.
  3. On `there`, type "Sync my memory".
     - See: "not brought together, because both machines changed M-0002 "Boiler serviced in March"; both versions are kept".

- [ ] **H-5** A note added on each machine under the same memory: both are kept, in one sync.
  It proves C-4.10: two machines that only added to a memory never stop the sync.
  1. On `here`, type "Note on M-0001: the sticker is faded".
     - See: a line that says M-0001 is noted.
  2. On `there`, type "Note on M-0001: the contract renews in January, then sync my memory".
     - See: a line that says M-0001 is noted, then "nothing arrived, changes left, no new piece."
  3. On `here`, type "Sync my memory".
     - See: "M-0001: the notes of both machines kept."
  4. On `here`, type "Read M-0001".
     - See: its text, then the sticker's note, then the contract's note, each once.

## For the gate: one row a promise

For the gate, which checks that each promise of the contract has one row here, and for the assistant; nothing here is yours to read.

| Clause | What is checked | Automated | By hand |
|---|---|---|---|
| C-4.1 | arrived, left, nothing new, no remote; a repository that keeps its own history, synced with its own remote; a drawer made inside it, leaving and arriving with it, its row with it | 6 checks · writes | H-2 |
| C-4.2 | the number, a link rewritten, an attached file's folder | 3 checks · writes | H-3 |
| C-4.3 | new pieces on both sides in one merge by Lorisse that undo never takes back, the counters, the journal's day | 3 checks · writes | — |
| C-4.4 | the same piece's text changed on both sides, not brought together by C-4.10: named; the folder byte for byte as before, nothing sent | 2 checks · writes | H-4 |
| C-4.10 | a note on each machine under one piece both kept, sent, the other copy the same file; notes in date order and the later `updated:`; the same note once; a title changed on one side and a note on the other both kept; a title changed differently given up, the piece named, the folder as it was; notes on both and a line of the text changed differently given up; a number given twice and notes on both resolved in one sync, the links following; a failure midway puts the folder back | 8 checks · writes | H-5 |
| C-4.5 | a remote path that does not exist; the environment forbids a terminal question | 2 checks · output | — |
| C-4.6 | the line written as text, `plop` arrives, a filing sent, a send that fails does not fail the filing | 4 checks · writes | H-1, H-2 |
| C-4.7 | no network in the program's sources, the new folder included; git the only program started | 1 check · the program's sources | — |
| C-4.8 | a session on a branch of its own: what it files reaches the remote's main branch and the other machine, what the other filed arrives, a number given on both sides across the branches, the same piece changed on both given up, the main branch refused by the remote and the pieces sent to the session's branch and said, the main branch asked of the remote or found by name, a remote with neither as before, the automatic path and its refusal | 10 checks · writes | — |
| C-4.9 | the program started with the word: what was filed sent and received, the tool's answer printed, the code 0; a remote not reached, its sentence and another code; started held, one sentence, nothing sent nor changed, another code; no memory folder, its sentence and another code | 4 checks · output, exit code and writes | — |

## Run log

| Date | Who | Steps | Verdict | Notes |
|---|---|---|---|---|
