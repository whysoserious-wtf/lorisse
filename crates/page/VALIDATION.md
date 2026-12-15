# page — validation

> written by Lorisse 2026-12-15 · reviewed by the owner: not yet

Human file; format: `docs/contract_spec.md`.

| Last run | Where it stands | Waiting on |
|---|---|---|
| never by you | Built and green in its own tests on Windows: the program started on a free port and spoken to in HTTP, with a stand-in script. Not yet tried with a browser, nor on the server. | Lorisse's try, then the steps by hand she writes. |

This part is validated two ways:

- **By the gate**: the program is started on a free port of the machine's own address and spoken to in HTTP, with a stand-in script that echoes, sleeps or fails; neither the network nor a browser is needed. Promise by promise, it is in the table at the end.
- **By hand**: the steps come after Lorisse's try with a browser and the real script; she writes them here.

## For the gate: one row a promise

For the gate, which checks that each promise of the contract has one row here, and for the assistant; nothing here is yours to read.

| Clause | What is checked | Automated | By hand |
|---|---|---|---|
| C-4.1 | the title given and the default one, the conversation, the field, the send and new-conversation buttons; a title holding HTML shown as text; the field off and the waiting line while a sentence runs | 4 checks · output | after Lorisse's try |
| C-4.2 | nothing in the page that points elsewhere; the page's policy lets it reach its own address only | 1 check · output | after Lorisse's try |
| C-4.3 | an answer holding a script comes back as plain text; the page's code puts every line in as text and never as HTML | 1 check · output | after Lorisse's try |
| C-5.1 | the two words, `new` then `continue`, and the conversation's identifier; two conversations kept apart | 2 checks · input | — |
| C-5.2 | a sentence holding quotes, `;`, `&&`, `$(...)` and a newline reaches the script's input unchanged, its arguments still two; an identifier not made by the program, or none, runs nothing | 2 checks · input | — |
| C-5.3 | a second sentence while one sleeps: one line, nothing run; the next one after it is answered | 1 check · output | — |
| C-5.4 | a script past its time set is stopped, one line, the conversation goes on; two minutes when none is set | 2 checks · output | — |
| C-5.5 | the output is the answer, bytes that are not UTF-8 replaced; an error gives one line and nothing of what was printed | 2 checks · output | — |
| C-6.1 | the program bound to the machine's own address answers nothing on another address of the machine (skipped with a line when it has none); the machine's own address when none is given | 2 checks · output | — |
| C-6.2 | without the token, with a wrong or a cut one, from another origin or `null`: refused, nothing run; from the page's own origin: answered. With the allowed origins given: one of them passes whatever the host; a wrong or missing origin runs nothing; the page under a foreign host: not found, no token; under the address bound or an allowed host: served; the origins as given, compared, and refused when malformed | 7 checks · output | — |
| C-6.3 | other paths and methods: not found; a body over the size and a head over its size: refused, nothing run; a body at the size: taken; a request that cannot be read: refused, the program goes on | 7 checks · input | — |
| C-6.4 | no file in the program's folder after sentences, an error and a refusal; one printed line a request, path and code, nothing of a sentence nor an answer | 1 check · writes | — |
| Behaviour | the script not there, or a folder: the program does not start and names the path; an empty sentence runs nothing | 3 checks · output | — |

## Run log

| Date | Who | Steps | Verdict | Notes |
|---|---|---|---|---|
