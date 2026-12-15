# voice — validation

> written by Lorisse 2026-12-15 · reviewed by the owner: not yet

Human file; format: `docs/contract_spec.md`.

| Last run | Where it stands | Waiting on |
|---|---|---|
| never by you | Built and green in its own tests on Windows without the engines: the service started on a free port with a fake engine and spoken to in HTTP. Not yet tried with the real models, a microphone, nor over the private network. | Lorisse's try with the real models, then the steps by hand she writes. |

This part is validated two ways:

- **By the gate**: the service is started on a free port of the machine's own address with a fake engine that chooses a voice and a text by the sound's first sample; no model, no graphics card, no microphone is needed. Promise by promise, it is in the table at the end.
- **By hand**: the steps come after Lorisse's try with the real models and the microphone; she writes them here.

## For the gate: one row a promise

For the gate, which checks that each promise of the contract has one row here, and for the assistant; nothing here is yours to read.

| Clause | What is checked | Automated | By hand |
|---|---|---|---|
| C-4.1 | a WAV in the plain format answered 200, plain text, the text and nothing else; the plain format read, an answer always plain text | 3 checks · output | after Lorisse's try |
| C-4.2 | the voice named with its score for two voices taught; a voice under the score said `unknown` with its score; the closest voice wins | 2 checks · output | after Lorisse's try |
| C-4.3 | a second sound while one is heard: 409, one line, not heard; the next one after it answered | 1 check · output | — |
| C-4.4 | another rate, two channels, 8 bits, a cut WAV, not a WAV, text, nothing: 400, one line, nothing heard; longer than the time set: 413, one line, nothing heard, at the time set: answered; a body over 4 MiB: 413, nothing heard | 5 checks · input | — |
| C-5.1 | a voice print kept as a name and numbers only and read back; a damaged line left aside; the names a voice may take. The phrase said at the microphone is by hand | 3 checks · writes | after Lorisse's try |
| C-5.2 | started for one name: its voice gets text, another voice and an unknown one get 403, one line, no text; started for two names, both get text | 1 check · output | — |
| C-5.3 | started for no name: an unknown voice gets its text and `unknown`, a taught one its name | 1 check · output | — |
| C-6.1 | the machine's own address when none is given; bound there, it answers, and nothing on another address of the machine (skipped with a line when it has none) | 2 checks · output | — |
| C-6.2 | after sounds of each kind, a refusal and a request it cannot read: no file in the program's folder; one printed line a request, method, path, code and time, nothing of a text nor a name | 1 check · writes | — |
| C-6.3 | `GET /ready` answered; other paths and methods: 404, nothing heard; a request it cannot read: 400, the service goes on; the start line takes only its options | 3 checks · input | — |
| Behaviour | a speech model, a voice-print model, or one named elsewhere, not there: the program does not start and names the file; silence: an empty text, `unknown`, no engine asked; nothing said by the speech model: an empty text, `unknown` | 3 checks · output | after Lorisse's try |

## Run log

| Date | Who | Steps | Verdict | Notes |
|---|---|---|---|---|
