# sync — contract

> written by the sync pass 2026-11-30 · reviewed by the owner: not yet

Human file; format: `docs/contract_spec.md`. Stage design: the clause ids may still change.

## 1. Role

The part of the plugin's program that keeps one person's memory the same on each of their machines, through their own remotes, without their running git or checking.

## 2. Does and does not

- Brings each repository of the memory folder in step with its own remote, on a call or by itself: sync.
- Writes the person's choice of an automatic sync in the folder's settings: sync with auto.

Does not:

- Say the state of sync and what arrived at the start of a conversation, or offer the automatic sync → `opening`.
- Make a commit for a filing → `writing`, `keeping`, `files`, `drawers`, `first_day`, through `store`.
- Set a remote, make one, or hold a key to reach it → the person's own git.

## 3. Depends on

`store`, `tools`, `reading`, `opening`. Nothing else from the repository.

## 4. In step on several machines

We want a person with their memory on two machines to never run git and never check: what one filed is on the other, by itself, and nothing is ever lost or guessed.

- **C-4.1** `sync` brings each repository of the memory folder in step with its own remote: what was filed elsewhere arrives, what was filed here leaves. It says, in plain words and by repository, how many pieces arrived and how many left. A repository with no remote, or not on this machine, is said in one line and is never an error.
- **C-4.2** A piece filed here and not yet sent, whose number was also given on another machine, takes the next number free on both; every link to it follows; the answer names the old and the new number. The person is never asked to choose.
- **C-4.3** Two machines that only filed new pieces, counted, or wrote the same day's journal are always brought together without a question: the counters take the highest value, the day's page keeps the lines of both.
- **C-4.4** When the same piece, or the same settings page, was changed on both machines in a way C-4.10 does not bring together, `sync` gives up for that repository: the folder is left exactly as it was, nothing is sent, and the answer names what was changed on both sides and says both versions are kept.
- **C-4.10** A piece both machines only added to is brought together without a question: the notes each machine put under it are all kept, each once, in the order of their dates, and the piece's own text, which neither changed, stays. The answer says which pieces were brought together so. Two machines that changed the piece's own text, its title or its kind differently are not guessed at: that is C-4.4.
- **C-4.5** A remote that does not answer changes nothing here and is said in one sentence; no call ever waits on a question asked at a terminal.
- **C-4.6** `sync` with `auto` writes the person's choice in the folder's settings. With it on, `plop` syncs before it reads and says what arrived, and each filing is sent after its commit; a send that fails never fails the filing, and one sentence says it leaves at the next sync. With it off, the program reaches a remote only when `sync` is called.
- **C-4.7** The program itself opens no connection: it only starts git, toward the remotes the person set, and nowhere else.
- **C-4.8** A session opened on a branch of its own is a machine like another: the Claude app's cloud opens each session on a branch it makes, not on the remote's main one. There `sync` brings in the remote's main branch and sends to it, by the same rules as above, so what is filed in such a session is on the other machines at their next sync and never stays on the session's branch. When the remote refuses a send to its main branch, nothing is lost: the pieces are sent to the session's branch, and the answer says so and names it.
- **C-4.9** The program started with the word `sync` brings the memory in step as the tool `sync` does, prints what the tool would answer, and ends: no session, no agent, nothing else read or written. So a script can send what an agent filed without the agent holding that power. Started held (`tools` C-7.1), it refuses in one sentence and syncs nothing.

## 5. Behaviour

| Situation | Reaction |
|---|---|
| The remote not reached | one line for that repository; its folder as it was; the other repositories synced; no error |
| Both sides changed the same piece | that repository not brought together: the piece named by its number and title, both versions kept, nothing sent; the other repositories synced |
| The memory folder not under git | one line: nothing to sync; no error |
| No remote | one line: it stays on this machine; no error |
| A repository not on this machine | one line that says so; no error |

## 6. Wanted, not promised yet

- A piece changed on both machines in places that do not touch, brought together line by line.
- The links to a renumbered piece from a piece of another repository that keeps its own history are not rewritten yet.

## 7. Non-goals

- A remote the person did not set, or a service of Lorisse's own between the machines.
