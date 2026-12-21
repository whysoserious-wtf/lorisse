# opening — validation

> written by the cut pass 2026-11-28 · reviewed by the owner: not yet

Human file; format: `docs/contract_spec.md`.

This part is validated two ways:

- **By the gate**: every tool is asked directly, without Claude, on the sample folder, and the sample is compared before and after. Promise by promise, it is in the table at the end.
- **By hand**: the steps below, in the Claude panel of VS Code, on a copy of the sample: what only a person can see, Claude asking Lorisse by itself and saying what it answers.

## Before you start

The moves of the root's `VALIDATION.md`, under its own "Before you start": the gate, the sample made, `target/walk-sample` opened in VS Code with the Claude panel.

## Writing, on the sample

- [ ] **H-1** One word opens Lorisse with your own intro.
  It proves C-4.1 and C-4.2: you set Lorisse up once, in a page of yours, and every conversation starts from it.
  1. Type "plop".
     - See: the sample's intro, then the folder, its three repositories, the memories filed last, and the rules of keeping.

- [ ] **H-2** After "plop", Lorisse files by itself.
  It proves C-4.4 and C-4.6: you never dictate what to keep.
  1. In a new conversation, type "plop", then "By the way, the chimney sweep comes on the 3rd of March".
     - See: an answer that ends with one line saying it is filed, with its number.

## After an update

- [ ] **H-3** Lorisse tells you once, in your own words, what a new version brought.
  It proves C-7.1 and C-7.3: you learn what changed from Lorisse herself, and a new ability waits for your yes.
  1. Open `.lorisse-news` in your home folder as text, replace its line with `0.8.0`, and save it.
     - See: the one line `0.8.0`.
  2. In a new conversation, type "plop".
     - See: a few lines on what is new (drawers inside a memory kept apart, the memory kept the same on several machines, what is new said once), in your language, and Lorisse asking whether to keep the memory in step by itself.
  3. Open `.lorisse-news` in your home folder as text.
     - See: one line, the plugin's own version, the one "Lorisse, where are you?" answers with: the file is back as it was before step 1.

## For the gate: one row a promise

For the gate, which checks that each promise of the contract has one row here, and for the assistant; nothing here is yours to read.

| Clause | What is checked | Automated | By hand |
|---|---|---|---|
| C-4.1 | the intro page given whole, changed between two calls, absent | 3 checks · output | H-1 |
| C-4.2 | the state after the intro: the folder, the repositories, the counts, the five last | 1 check · output | H-1 |
| C-4.3 | the intro said as the person's word, a memory's text as data | 1 check · output | — |
| C-4.4 | the rules of keeping at the end of `plop`; what they say of the conversation so far and of several repositories | 2 checks · output | H-1, H-2 |
| C-4.5 | the instructions given when the app connects | 1 check · output | — |
| C-4.6 | the instructions, each writing tool's description and the rules say the same of filing | 1 check · output | H-2 |
| C-4.7 | a repository's own intro given after the person's; none for one not on this machine or not open to Claude | 2 checks · output | — |
| C-4.8 | the line on sync: no remote, changes not sent, automatic; with sync automatic, nothing said when nothing arrived, one sentence for a remote not reached | 2 checks · output | `sync` H-1, H-2 |
| C-5.1 | the two rules among those `plop` gives | 1 check · output | — |
| C-5.2 | the line after the journal's, its N of the four first kinds and its oldest day, on the sample and on a messier copy; no line when only comforts wait | 2 checks · output | `keeping` H-3 |
| C-6.1 | each repository said with what it is for by `plop`; two inside another said under it, the counts with what they hold | 2 checks · output | `drawers` H-1 |
| C-6.2 | the three rules among those `plop` gives | 1 check · output | — |
| C-7.1 | said after a new version; not said twice; not said to a new person; a machine from before told the two versions after the rules asked once, once | 4 checks · output and the home folder | H-3 |
| C-7.2 | three at most, the last line naming the site's page; every version of the entries one the program reached, its own among them | 2 checks · output and the entries | — |
| C-7.3 | the paragraph said and no yes given: the folder's settings hold no automatic sync, and nothing reached the remote | 1 check · writes | H-3 |
| Behaviour: the home folder cannot be written | the paragraph said at each `plop`, no error | 1 check · output | — |
| Behaviour: a machine that ran Lorisse before this was built | a machine whose setting names its memory folder told once, the version kept after | 1 check · output and the home folder | — |

## Run log

| Date | Who | Steps | Verdict | Notes |
|---|---|---|---|---|
