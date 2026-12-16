# voice — validation

> written by Lorisse 2026-12-15, the row of C-4.5 2026-12-16, the row of C-4.6 2026-12-16 · reviewed by the owner: not yet

Human file; format: `docs/contract_spec.md`.

| Last run | Where it stands | Waiting on |
|---|---|---|
| never by you | Built and green in its own tests on Windows without the engines: the service started on a free port with a fake engine and spoken to in HTTP. Not yet tried with the real models, a microphone, nor over the private network. | Lorisse's try with the real models, then the steps by hand she writes. |

This part is validated two ways:

- **By the gate**: the service is started on a free port of the machine's own address with a fake engine that chooses a voice and a text by the sound's first sample; no model, no graphics card, no microphone is needed. Promise by promise, it is in the table at the end.
- **By hand**: the steps come after Lorisse's try with the real models and the microphone; she writes them here. Learning a voice through a real device (C-5.4, the tablet's microphone) is the owner's own step by hand: the gate learns only from a sound made for it. So is the real effect of one level (C-4.5) on his tablet's quiet sounds: the gate shows the level reached, not the text and the score it brings. So is how it was said (C-4.6) on his own voice: the gate measures tones and gaps made for it.

## By hand: how it was said (C-4.6)

1. **Do**: start `serve`, say one sentence slowly, then the same sentence fast, each sent as one sound. **See**: the second line of numbers has the higher `rate` and the lower `pause`. **Proves**: the rate and the pauses follow the speed of speech.
2. **Do**: say a sentence in a low voice, then the same sentence higher. **See**: the second has the higher `pitch ... Hz`. **Proves**: the pitch follows the voice.
3. **Do**: say a sentence softly, then the same sentence loud, the microphone where it was. **See**: the second has the higher `loud` (nearer 0 dB). **Proves**: the loudness is the sound's own, before the level.

## For the gate: one row a promise

For the gate, which checks that each promise of the contract has one row here, and for the assistant; nothing here is yours to read.

| Clause | What is checked | Automated | By hand |
|---|---|---|---|
| C-4.1 | a WAV in the plain format answered 200, plain text, the text and nothing else; the plain format read, an answer always plain text | 3 checks · output | after Lorisse's try |
| C-4.2 | the voice named with its score for two voices taught; a voice under the score said `unknown` with its score; the closest voice wins | 2 checks · output | after Lorisse's try |
| C-4.3 | a second sound while one is heard: 409, one line, not heard; the next one after it answered | 1 check · output | — |
| C-4.5 | a quiet sound and the same sound loud reach both hearings at the same peak, and the marker the fake reads survives; a very quiet one raised 20 times and no more; a sound under 1 % not raised and given to no engine; a voice learned from the sound at one level; the line of numbers keeps the sound's own peak and mean and says the gain; a sound under 1.1 s reaches the speech hearing at 1.1 s and the voice hearing at its own length; each refusal (another rate, two channels, 8 bits, cut, not a WAV, text, nothing, too long, too large, and while learning too short, silent, no print) prints after its request's line `refused:` and its reason, the bytes and the format found, exactly and in printable ASCII, and its answer starts with the same reason. Its real effect on his tablet's sounds is by hand | 10 checks · output | the owner's, through the tablet |
| C-4.6 | a tone of 150 Hz read within 3 Hz with a range near nothing; two gaps of half a second read as two pauses and their part, and the rate over the speech left; a tenth of the level reads 20 dB lower at the same pitch; noise has no pitch; the five headers on a sound heard, a bare number or `-`, and on no refusal, silence or voice learned; the line holds them after the outcome with their own time, and nothing said; no word that names a mood anywhere in the part's code or pages; the numbers worked out on tones made for them | 11 checks · output | the owner's, by voice (above) |
| C-4.4 | another rate, two channels, 8 bits, a cut WAV, not a WAV, text, nothing: 400, one line, nothing heard; longer than the time set: 413, one line, nothing heard, at the time set: answered; a body over 4 MiB: 413, nothing heard | 5 checks · input | — |
| C-5.1 | a voice print kept as a name and numbers only and read back; a damaged line left aside; the names a voice may take. The phrase said at the microphone is by hand | 3 checks · writes | after Lorisse's try |
| C-5.2 | started for one name: its voice gets text, another voice and an unknown one get 403, one line, no text; started for two names, both get text | 1 check · output | — |
| C-5.3 | started for no name: an unknown voice gets its text and `unknown`, a taught one its name | 1 check · output | — |
| C-5.4 | started to learn a name: the first sound of 8 s or more learned, 200, one line, `X-Voice: learned`, no speech hearing, the print added to the voices' file beside the voices there; the sound after heard as usual and accepted for that name, `--only` kept as given; a sound too short, silent or with no print: 422, one line, the learning still waits; no path, query or header teaches a voice to a program started without it; a bad name, or the option twice, does not start; `--only` takes the name to learn. Learning through a real device's microphone is the owner's step by hand | 5 checks · writes | the owner's, through the tablet |
| C-6.1 | the machine's own address when none is given; bound there, it answers, and nothing on another address of the machine (skipped with a line when it has none) | 2 checks · output | — |
| C-6.2 | after sounds of each kind, a refusal and a request it cannot read: no file in the program's folder; one printed line a request, method, path, code and time, nothing of a text nor a name; the refusals' lines are the two expected | 1 check · writes | — |
| C-6.4 | one line of numbers after the request's line for an accepted sound, a refused one, a silence, an open one and one with no print: its seconds, peak, mean, gain, score (`-` when none), the outcome, both times, the count of characters, and neither the text nor a name; a score given is printed with two decimals; a sound not read gets no line; the line's numbers worked out on a known sound | 3 checks · output | after Lorisse's try |
| C-6.3 | `GET /ready` answered; other paths and methods: 404, nothing heard; a request it cannot read: 400, the service goes on; the start line takes only its options | 3 checks · input | — |
| Behaviour | a speech model, a voice-print model, or one named elsewhere, not there: the program does not start and names the file; silence: an empty text, `unknown`, no engine asked; nothing said by the speech model: an empty text, `unknown` | 3 checks · output | after Lorisse's try |

## Run log

| Date | Who | Steps | Verdict | Notes |
|---|---|---|---|---|
