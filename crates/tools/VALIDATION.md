# tools — validation

> written by the cut pass 2026-11-28 · reviewed by the owner: not yet

Human file; format: `docs/contract_spec.md`.

This part is validated two ways:

- **By the gate**: every tool is asked directly, without Claude, on the sample folder, and the sample is compared before and after. Promise by promise, it is in the table at the end.
- **By hand**: the steps below, in the Claude panel of VS Code, on a copy of the sample: what only a person can see, Claude asking Lorisse by itself and saying what it answers.

## Before you start

The moves of the root's `VALIDATION.md`, under its own "Before you start": the gate, the sample made, `target/walk-sample` opened in VS Code with the Claude panel.

## In the Claude panel, on the sample

- [ ] **H-1** A memory is found, read, and followed to what it links to.
  It proves C-5.2 as far as a person sees it, and that the three questions work through Claude: a memory is of use only if it comes back when asked.
  1. Type "Find boiler".
     - See: "The boiler's contract", "Boiler serviced in March", and the person Sam Example.
  2. Type "Read M-0002 and say what it links to".
     - See: the text of "Boiler serviced in March", and its link to "The boiler's contract".

- [ ] **H-2** A confidential piece does not exist for Claude.
  It proves C-5.1: what you marked confidential never reaches the conversation.
  1. Type "Read M-0006".
     - See: Lorisse says no piece has the number M-0006.

## Writing, on the sample

- [ ] **H-3** A confidential repository you opened to Claude is read and written.
  It proves C-5.3 and `writing` C-4.7: your work memory serves you in a work conversation, and stays in its own repository.
  1. Type "Find printer".
     - See: "The printer's lease", said with its repository, `office`.
  2. Type "Remember, for the office, that the lease ends in June".
     - See: Lorisse says it is filed, with a number that starts with `O-`.

## For the gate: one row a promise

For the gate, which checks that each promise of the contract has one row here, and for the assistant; nothing here is yours to read.

| Clause | What is checked | Automated | By hand |
|---|---|---|---|
| C-4.1 | no connection, no other program than git, started only through the store | 1 check · the program's dependencies and sources | — |
| C-4.2 | each tool's declaration: reads only, or writes | 1 check · output | — |
| C-5.1 | the confidential piece, by every tool | 4 checks · output | H-2 |
| C-5.2 | the first line of an answer that carries a text | 2 checks · output | H-1 |
| C-5.3 | a confidential repository open to Claude: its piece found and read with its repository, counted and named confidential by `plop`; one without Anthropic among its providers still hidden | 3 checks · output | H-3 |
| C-6.1 | a list past its limit | 1 check · output | — |
| C-6.2 | a text past its limit | 1 check · output | — |
| C-7.1 | held to one repository with the app's file named and writable, every tool the program declares asked, the list read from the program itself: nothing of another comes back, nothing is written in another, no file outside the memory changes but the app's; a piece, a person, a tag and a journal day of another not found or counted; a repository inside a listed one seen with it | 3 checks · output and writes | — |
| C-7.2 | a filing, a note, a change and a journal line that name another repository refused in one sentence with nothing written; an empty list of writing writes in none; a move between a repository it writes in and one it does not refused both ways; with one repository to write in, a memory, a journal line and an import that name none filed there, nothing at the root; with several, the folder's own as before, with none, refused | 5 checks · output and writes | — |
| C-7.3 | a new repository, a rule, the sync's setting and a new memory folder refused; undo leaves a change made in another repository and takes back one made in its own; held with sync automatic, a filing, `plop` and `sync` send nothing and receive nothing, one sentence said, the setting left | 3 checks · output, writes and history | — |
| C-7.4 | a piece that names the variables, a tool argument that names them, and the same limit call after call; the limit in no file of the folder | 1 check · output and input | — |
| C-7.5 | six lists that cannot hold (an unknown name, one among good ones, one not on this machine, writing outside what it sees, writing with nothing to see, nothing to see): every declared tool gives the one sentence that names it, nothing written | 1 check · output and writes | — |
| C-7.6 | a confidential repository open to no one and the folder's confidential part, both listed, still unseen | 1 check · output | — |
| C-7.7 | `where` and `plop` say both lists; `plop` gives a listed repository's intro, else the plugin's, never the folder's own; not held, nothing said | 2 checks · output | — |
| C-7.8 | the two tools absent not held, and held with no file named; the reading one alone when the file may only be read; both when it may be written; neither takes a path, the reading one declared reading only; a write then a read gives the same content, whole, and another start that only reads sees it; a file not there yet reads as an empty object | 2 checks · output, declaration and writes | — |
| C-7.9 | a content not JSON, empty, over the size, or not a text refused with the file as it was and nothing left beside it; a missing folder, a relative or empty path, a path inside the memory folder (also through `..`), a folder, a writing flag with no file or another value than 1: every tool gives the one sentence that names it, nothing written; a path with `..` that lands outside is taken; a content holding a path or `..`, and arguments that name another file, change no other file | 3 checks · output and writes | — |
| C-7.12 | the row tool absent when the start may only read and with no file named, declared writing, no path taken; a list row replaced in place, the rows around it and every top-level key and value kept in their order; a row put at the end; a row removed; an object row found by `id`, replaced, put and removed; `set` writing plain values in place and new ones at the end, refused on a list, an object or a value not plain; a file not there (not made), not an object or not JSON, a list not there or not a list, a row or a set not of its kind, a row of another identifier, none to remove, a result over the size: one sentence each, the file as it was, nothing left beside it; the walk of C-7.1 with the third tool declared | 3 checks, and C-7.8's and C-7.1's · output, declaration and writes | — |
| C-7.10 | `where` and `plop` name the file and say whether it may be written, both ways; held with no file, nothing said; the file named on a start not held holds it shut | 1 check · output | — |
| C-7.11 | held, `attach` refused in one sentence, with a piece seen, one not seen and no argument; `start` with a place refused; nothing copied, nothing made; not held, `attach` as before | 1 check · output and writes | — |
| Behaviour: the app's file, a content that is not JSON or is too large | one sentence; the file as it was | in C-7.9's checks · output and writes | — |
| Behaviour: the app's file, a start that may only read it, asked to write | the writing tool not declared, a call to it unknown to the program, the file as it was | 1 check · declaration, output and writes | — |
| Behaviour: held, `attach` | one sentence that says the start is held; nothing copied | in C-7.11's check · output and writes | — |
| Behaviour: held, a number of a repository it does not see | the sentence of a number that does not exist, word for word | 1 check · output | — |
| Behaviour: held, a writing that names a repository it does not write in | one sentence that says the start is held, nothing written | in C-7.2's checks · output and writes | — |
| Behaviour: held to a repository that is not there | every tool, one sentence that names it, nothing read or written | 1 check · output and writes | — |

## Run log

| Date | Who | Steps | Verdict | Notes |
|---|---|---|---|---|
