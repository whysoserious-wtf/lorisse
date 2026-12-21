# keeping — contract

> written by the cut pass 2026-11-28 · reviewed by the owner: not yet

Human file; format: `docs/contract_spec.md`. Stage design: the clause ids may still change. Every clause here is moved word for word from the root's contract; the root's `VALIDATION.md` gives each one's id of before.

## 1. Role

The part of the plugin's program that keeps the memory true, a memory corrected or put aside, and keeps the days in the journal.

## 2. Does and does not

- Corrects a memory that was wrong, and puts aside one that no longer holds: change, retire.
- Keeps the days: what happened and what was decided, a page a day: journal.
- Says what waits for a tidy-up, and changes nothing: tidy.

Does not:

- Ask the person about a finding, or act on the answer → the skill, with `change`, `retire`, `note`, `move`.

- Say in the rules of `plop` when a fact is changed or retired → `opening`.
- File a new memory, take a change back → `writing`.
- Write the piece's file, make the commit → `store`.

## 3. Depends on

`store`, `tools`, `reading`. Nothing else from the repository.

## 4. Keeping the memory true

We want a memory that stays right as life changes: what was wrong is corrected, what no longer holds is put aside, and nothing is lost.

- **C-4.1** `change` replaces what the call names of a memory or of a person: its text, its title, its kind, its tags. What the call does not name is unchanged. It is one commit; the text before stays in the folder's history, and `undo` brings it back.
- **C-4.2** `retire` marks a memory as no longer holding, with the reason given, as one commit. Nothing is deleted: `read` still gives it, said as retired with its reason; `search` gives it after the others, said as retired; the count `plop` gives leaves it out.
- **C-4.3** `retire` can name the memory that takes its place: the two are linked, and reading the retired one names the other.

## 5. The journal

We want the days kept as well as the facts: what happened and what was decided, a page a day, in the person's own folder.

- **C-5.1** `journal` adds an entry to the page of a day, today unless the call names another: the time and the text, at the end of the page. What was there is unchanged. It is one commit, and `undo` takes it back. With several repositories it goes to the one the call names, otherwise to the folder's own.
- **C-5.2** `read`, given a day, gives that day's page. `search` finds in the journal as in the memories, each match said with its day.
- **C-5.3** `plop` says, after the state, the last day the journal was written.

## 6. The tidy-up

We want a memory that does not rot in silence: what waits for a tidy-up is found by the program, for nothing, and said; the person answers, and only then does anything change.

- **C-6.1** `tidy` says what in the memory waits for a tidy-up and changes nothing: no file is written, no commit is made, no program is started.
- **C-6.2** What it finds is found by rule, the same at every call for the same folder and the same day, and in this order: a piece, retired or not, whose title or text holds the shape of a bank number; a piece not retired that carries a date now passed, with no note since that date; a piece not retired of a kind that waits for something, not touched for thirty days; the captures never sorted; two pieces not retired with the same title, case, accents and spaces aside; a piece with more than eight notes; a title over eighty characters; a piece with no tag; a link to a piece that does not exist. A retired piece is in no finding but the first.
- **C-6.3** A bank number found is never printed, whole or in part: the answer names the piece.
- **C-6.4** The answer gives at most five findings, or as many as the call asks up to twenty, each in one line: the piece's number, its repository, its title, what was found and its fact (the date, the days, the count). It never gives a piece's text. It ends with one line per kind of finding, giving its count in all whatever the limit. The call can name pieces to leave out, and one kind to keep.
- **C-6.5** `tidy` shows nothing `search` would not: a piece of a confidential part is neither found nor counted (`tools` C-5.1, C-5.3), and a held start finds only in the repositories it sees (`tools` C-7.1).

## 7. Behaviour

| Situation | Reaction |
|---|---|
| `retire` of a memory already retired | one sentence that says so; nothing written |
| `read` of a day with no page | one sentence that says so |
| `tidy` on a memory with nothing to tidy | one sentence that says so |
| `tidy` asked for a kind of finding it does not know | one sentence that names the kinds it knows |

## 8. Wanted, not promised yet

- What a rule cannot find: two pieces that contradict, a piece in the wrong repository, two pieces to bring into one, each as a proposal.
- A finding the person said to leave, not said again.
- A text emptied on the person's word, where putting aside leaves it in the file.
- A capture never sorted given by `read`.

## 9. Non-goals

- `tidy` never changes, retires or moves a piece: the person's answer does, through the tools there are.
