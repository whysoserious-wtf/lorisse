# voice — a sound in, the text heard and whose voice it is out

> written by Lorisse 2026-12-15 · reviewed by the owner: not yet

`lorisse-voice` is a small program on the person's own machine. It takes a sound over HTTP and answers the text heard, and whose voice it was. A page's hearing script calls it; a private network's own tool carries it to the person's devices, never this program.
What it promises: `CONTRACT.md`. How that is checked: `VALIDATION.md`.

## The words
- **a sound**: a WAV, 16 kHz, one channel, 16-bit whole numbers; the only format taken.
- **the speech model**: the file that turns a sound into text.
- **a voice print**: the numbers the voice-print model draws from a voice; a voice is taught and kept as one, never as sound.
- **the score**: how close a sound's print is to the closest voice taught, from 0 to 1; at or above `--same`, it is that voice.

## The folder layout
```text
voice/
├── Cargo.toml       a workspace of its own; the feature `engines` (on by default) brings the real engines
├── src/main.rs      reads the start line, checks the models are there; serve, teach or hear
├── src/options.rs   the start line and its defaults
├── src/server.rs    binds, one thread a connection; the routes, one sound at a time, the voice check
├── src/http.rs      reads one request, writes one answer, closes
├── src/wav.rs       the WAV read and checked; silence told
├── src/voices.rs    the voices' file: read, written, the closest voice
├── src/engine.rs    the seam: two questions, "what was said" and "whose voice"
├── src/real.rs      today's engines (feature `engines`)
├── src/mic.rs       the microphone, for `teach` only (feature `engines`)
├── src/fake.rs      the fake engine of the tests
└── tests/voice.rs   the service started on a free port with the fake, spoken to in HTTP
```

## The three start lines
```text
lorisse-voice serve --model <speech model file> [--listen <address:port>] [--only <name>]... [--seconds <n>] [--same <score>]
lorisse-voice teach <name> --model <speech model file>
lorisse-voice hear <file.wav> --model <speech model file>
```
Each also takes `--voice-model <file>` and `--voices <file>`, when they are not beside the speech model.

- **serve**: loads both models once, prints `listening on http://<address>` then `known voices: <names>`, and answers until it is stopped.
- **teach**: Enter starts, Enter stops; a phrase of twenty seconds or so (eight at least) said at the machine's microphone becomes a voice print kept under the name. Only the voice-print model is loaded; `--model` says where the files sit.
- **hear**: one WAV heard once; the closest voice, its score and the text are printed, for a try by hand.

## The routes
| Request | Answer |
|---|---|
| `POST /hear`, the body a WAV | 200, `text/plain; charset=utf-8`, the text heard and nothing else; headers `X-Voice` (the name taught, or `unknown`) and `X-Voice-Score` (two decimals) |
| the same, nothing said | 200, an empty text, `X-Voice: unknown` |
| the same, with `--only`, another voice | 403, one line that says the voice is another's, no text |
| the same, while another sound is heard | 409, one line: wait |
| not a WAV in the plain format | 400, one line, nothing heard |
| longer than `--seconds`, or a body over 4 MiB | 413, one line, nothing heard |
| a request it cannot read | 400, one line |
| the speech model failing on a sound | 500, one line |
| `GET /ready` | 200 `ready` |
| anything else | 404 |

A hearing script asks it with one line; the sound on its input, the text on its output:

```text
curl --silent --fail --data-binary @- -H "Content-Type: audio/wav" http://127.0.0.1:8788/hear
```

`curl --include` shows `X-Voice` and `X-Voice-Score` too.

## The models, today's choice
- **The speech model**: whisper.cpp's large model, the file the trial of 2026-12-12 used (a `ggml-*.bin`), run on the graphics card through `whisper-rs` with CUDA; the language is French.
- **The voice-print model**: `wespeaker_en_voxceleb_resnet34_LM.onnx`, through `sherpa-rs` (sherpa-onnx), expected beside the speech model.
- **The voices' file**: `voix.txt` beside the speech model, the trial's own; one line a voice print, the name, a tab, the numbers.

Another speech model can replace today's behind the same routes: it implements the two questions of `src/engine.rs`, and nothing a script sees changes.

## Try it with a WAV
```text
cargo build --release --manifest-path voice/Cargo.toml
voice/target/release/lorisse-voice hear C:/path/to/phrase.wav --model C:/path/to/models/ggml-large-v3-turbo.bin
voice/target/release/lorisse-voice serve --model C:/path/to/models/ggml-large-v3-turbo.bin --only <name>
curl --include --data-binary @C:/path/to/phrase.wav http://127.0.0.1:8788/hear
```
A WAV in the plain format: `ffmpeg -i in.m4a -ar 16000 -ac 1 -c:a pcm_s16le phrase.wav`.

```text
cargo test --no-default-features --manifest-path voice/Cargo.toml
```
The tests need no model, no graphics card and no microphone.

## Chosen, not promised
The choices of this build, for whoever works on the code; another can be made without the contract changing.
- `--listen`: `127.0.0.1:8788`; `--seconds`: 60, from 1 to 120 (a body of 4 MiB holds a little over 130 seconds); `--same`: 0.5, from 0 to 1.
- `--only` takes names taught: a name not in the voices' file stops the program at its start. A voice's name is 1 to 40 letters, digits, `-` or `_`; in `X-Voice`, a byte that is not printable ASCII is written `%XX`.
- Silence, told before any engine runs: a sound under 0.3 s, or never above 1 % of the full scale. The speech model answering an empty text counts as nothing said too.
- Whose voice is asked first; with `--only`, a voice refused is never turned into text. A voice print that cannot be drawn (a sound too short for it) counts as `unknown`, score 0.
- One sound at a time for the whole program. A request has 30 seconds to arrive whole; a head over 16 KiB is refused.
- Every answer: `Connection: close`, `Cache-Control: no-store`, `X-Content-Type-Options: nosniff`.
- The printed lines: the two at the start, then `<method> <path> <code> <n> ms` a request (`- -` for one it could not read); never a sound, a text or a name. `hear` prints its text: it is a try by hand, not the service.
- Built without the feature `engines`, the program checks the models are there, then says it cannot hear and stops.
