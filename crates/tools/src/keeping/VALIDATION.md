# keeping — validation

> written by the cut pass 2026-11-28 · reviewed by the owner: not yet

Human file; format: `docs/contract_spec.md`.

This part is validated two ways:

- **By the gate**: every tool is asked directly, without Claude, on the sample folder, and the sample is compared before and after. Promise by promise, it is in the table at the end.
- **By hand**: the steps below, in the Claude panel of VS Code, on a copy of the sample: what only a person can see, Claude asking Lorisse by itself and saying what it answers.

## Before you start

The moves of the root's `VALIDATION.md`, under its own "Before you start": the gate, the sample made, `target/walk-sample` opened in VS Code with the Claude panel.

## Writing, on the sample

- [ ] **H-1** A memory is corrected, and one that no longer holds is put aside.
  It proves C-4.1 and C-4.2: your memory stays true without anything being lost.
  1. Type "The boiler was serviced in April, not in March: correct it".
     - See: Lorisse says M-0002 is changed.
  2. Type "The boiler's contract is over: retire it", then "Find boiler".
     - See: Lorisse says M-0001 is retired; in the list it comes last, said as retired.

- [ ] **H-2** The day is kept.
  It proves C-5.1 and C-5.2: what happened today is found again by its day.
  1. Type "Write in the journal that the plumber came this morning", then "Read today's journal".
     - See: Lorisse says it is written; then today's page, with that line and its time.

- [ ] **H-3** Lorisse says what waits for a tidy-up, and changes nothing.
  It proves C-6.1 to C-6.4 and `opening` C-5.2: what rots in silence is said, and nothing moves before you answer.
  1. In a new conversation, type "plop".
     - See: after the line on the journal, "to tidy: 1, the oldest waiting since 2020-05-04" (the note about the roof, never sorted).
  2. Type "What should I tidy in my memory?".
     - See: Lorisse calls tidy and says M-0005 waits in the inbox since 2020-05-04, and C-0001 and O-0001 have no tag; then the count of each kind. Nothing is changed: no line says a filing.

## For the gate: one row a promise

For the gate, which checks that each promise of the contract has one row here, and for the assistant; nothing here is yours to read.

| Clause | What is checked | Automated | By hand |
|---|---|---|---|
| C-4.1 | a memory's text changed and read back, a title and tags changed with the text left; a person's text; one commit, and the text before back after an undo | 3 checks · writes | H-1 |
| C-4.2 | a memory retired with its reason: still read, said as retired; last in a search; left out of the count | 3 checks · writes | H-1 |
| C-4.3 | a memory retired for another: the two linked, the other named | 1 check · writes | — |
| C-5.1 | an entry added to today's page and to a named day, what was there left; one commit and its undo; in a named repository | 3 checks · writes | H-2 |
| C-5.2 | a day's page read; an entry found by a search, said with its day | 2 checks · output | H-2 |
| C-5.3 | the last day written, said by `plop` | 1 check · output | — |
| C-6.1 | `tidy` asked three ways: the folder byte for byte the same, its history without a new commit | 1 check · writes | H-3 |
| C-6.2 | each kind found by its rule, in its order, and its twin that is not (a note after the date, 29 days, eight notes, 80 characters); a retired piece in the bank number's alone; the same answer twice | 2 checks · output | H-3 |
| C-6.3 | a made-up bank number, in a text and in a title: the piece named, no four digits of the number in any answer | 1 check · output | — |
| C-6.4 | five lines at most, two or twenty when asked, the counts whole; `skip` and `kind`; no piece's text; a limit outside 1 to 20 | 3 checks · output | H-3 |
| C-6.5 | a confidential piece neither found nor counted, a repository open to Claude shown; a start held to the club finds only there | 2 checks · output | — |
| Behaviour: `tidy` on a memory with nothing to tidy | one sentence | 1 check · output | — |
| Behaviour: `tidy` asked for a kind it does not know | one sentence naming the kinds it knows | 1 check · output | — |

## Run log

| Date | Who | Steps | Verdict | Notes |
|---|---|---|---|---|
