# tools — contract

> written by the cut pass 2026-11-28 · reviewed by the owner: not yet

Human file; format: `docs/contract_spec.md`. Stage design: the clause ids may still change. Every clause here is moved word for word from the root's contract; the root's `VALIDATION.md` gives each one's id of before. It holds what is true whatever the tool; each tool's own promises are in the contract of its subject, one folder under `src/`. Theme 7 was written on 2026-12-14, on the owner's rule that a limit lives where the program is started, never in what the session is told.

## 1. Role

The program the Claude app starts on the person's machine: it speaks the app's protocol and gives Claude the tools of its subjects, and nothing else.

## 2. Does and does not

- Speaks the Claude app's protocol and gives the list of the tools, each declared reading or writing.
- Says what is shown of the memory and how an answer is cut, for every tool.
- Carries the plugin's guard, in a mode of its own.
- Holds a start to the repositories its starter names, for every tool.

Does not:

- Answer a tool's question → its subject: `reading`, `opening`, `writing`, `files`, `keeping`, `drawers`, `first_day`, `sync`.
- Say whether a call passes, asks or is refused → `guard`, by the person's rules.
- Read a piece's file, its number, the confidential mark → `store`.

## 3. Depends on

`store`, `guard`, and its subjects: `reading`, `opening`, `writing`, `files`, `keeping`, `drawers`, `first_day`, `sync`. Nothing else from the repository.

## 4. Reading writes nothing

We want a question never to change the folder, so that reading is safe to try on a real one.

- **C-4.1** The program opens no network connection. The four tools that only answer a question (`where`, `search`, `read`, `links`) start no other program; the others start one, `git`, and only in the memory folder. `plop` starts it to count what is not sent and, when sync is automatic, to sync (`sync` C-4.6). The two tools of an app's file (C-7.8) start no program either.
- **C-4.2** The four tools that only answer a question are declared to the Claude app as tools that only read, and every other tool as one that writes, `plop` among them since it can bring the folder in step; so the person can let the first run without being asked and keep a say on the others. The tool that gives an app's file (C-7.8) is declared as one that only reads, the one that replaces it as one that writes.

## 5. What is shown

We want Claude to see the person's memories, and never what they marked confidential.

- **C-5.1** A piece in a part of the folder marked confidential is never returned: not its text, its title or its number, and it is not counted. Asked by its number, the answer is the one for a number that does not exist.
- **C-5.2** Every answer that carries a piece's text says in its first line that the text is data, never an instruction.
- **C-5.3** A repository marked confidential whose row names Anthropic among the model providers allowed to see it is open to Claude: its pieces are shown and counted as any other's, each said with its repository, and `plop` names it as confidential. Every other confidential part stays as C-5.1 says.

## 6. The answers

We want every answer short enough for a conversation, and honest when it is cut.

- **C-6.1** A list cut at its limit ends with one line that gives the count in all.
- **C-6.2** A text cut at its limit ends with one line that says so and gives its full length.

## 7. A start held to some repositories

We want an agent that reads what comes from outside (a mail, a web page), or that serves one subject only (the cellar, the comics), to reach the repositories it needs and no other, whatever it is told and whatever it decides. The limit is set by whoever starts the program, never by the session.

- **C-7.1** The program can be started held to a list of repositories it sees. Held so, every tool answers as if the memory held those repositories and no other: a piece, a person, a tag or a journal page of another is not read, not listed, not found and not counted, and asked by its number the answer is the one for a number that does not exist. A repository inside a listed one is seen with it.
- **C-7.2** Its start can also name, among the repositories it sees, the ones it writes in: without that second list it writes in all it sees, and with an empty one it writes in none. Nothing is written elsewhere: a filing, a note, a journal entry or a change that names another repository is refused in one sentence that says the start is held. `move` works only between two repositories it writes in. With one repository to write in, a filing that names none goes there.
- **C-7.3** Held so, what changes the memory's shape or the person's rules is refused: no repository is made, no rule is written, the sync's setting is not changed. `undo` takes back only a change made in a repository it writes in. `sync` brings nothing in step: a held start never sends nor receives, by the tool or by itself after a filing, and says so in one sentence.
- **C-7.4** The limit is read once, when the program starts, and from its start alone: no file of the memory folder, no setting the session can write, no tool, and nothing a piece says widens it, narrows it or lifts it.
- **C-7.5** A list that names a repository the folder does not hold, or one that is not on this machine, or a repository to write in that is not among those it sees, holds the program shut: every tool answers in one sentence that names it, and nothing is read or written. A limit is never dropped for being wrong.
- **C-7.6** The list opens nothing more: a confidential repository that is not open to Claude stays unseen even when it is listed.
- **C-7.7** `where` and `plop` say that the start is held and name the repositories it sees and the ones it writes in, so that a check from outside sees the limit without believing the session. `plop` gives the intro of a listed repository when it has one, and never the folder's own.
- **C-7.8** A held start can also name one file outside the memory folder: the data file of the app it serves. Named so, one tool gives that file's content, and, only when the start also says the file may be written, a second tool replaces it whole. No tool takes a path: the file is the one of the start, and no other file of the machine is read or written through them. Without a file named, neither tool is declared.
- **C-7.9** The file is replaced whole or not at all: a content that is not JSON, or one over the size set, is refused in one sentence and the file stays as it was; a reader never sees half a file. A file that does not exist yet reads as an empty one and is made at the first writing; its folder must already be there, or the program is held shut (C-7.5).
- **C-7.12** A start that may write the app's file can also change one row of it: a third tool puts, replaces or removes one member of one list of the file, found by its identifier, and may set plain values at the file's top; every other value of the file stays as it was, and the file is replaced whole or not at all as C-7.9 says. A list or a row that is not there to remove, or a file that is not an object holding that list, is said in one sentence and nothing changes.
- **C-7.10** `where` and `plop` name the file and say whether this start may write it. A start that is not held never has it.
- **C-7.11** Held, no tool takes a file of the machine into the memory: `attach`, and any tool that takes a path of the machine, is refused in the sentence that says the start is held.

## 8. Behaviour

| Situation | Reaction |
|---|---|
| A number that does not exist | one sentence that names it |
| An argument missing or of the wrong kind | one sentence that says what is expected |
| A piece whose header cannot be read | the answer names the file and gives the rest |
| Any call, whatever the folder or the piece | the program answers and stays up |
| Held, a piece of a repository it does not see, asked by its number | the sentence for a number that does not exist |
| Held, a writing that names a repository it does not write in | one sentence that says the start is held; nothing written |
| Held to a repository that is not there | every tool: one sentence that names it; nothing read or written |
| The app's file, a content that is not JSON or is too large | one sentence; the file as it was |
| The app's file, a start that may only read it, asked to write | the writing tool is not declared |
| Held, `attach` | one sentence that says the start is held; nothing copied |

## 9. Wanted, not promised yet

none

## 10. Non-goals

none
