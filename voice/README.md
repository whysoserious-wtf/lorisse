# voice — a sound in, the text heard and whose voice it is out

> written by Lorisse 2026-12-15, the level and the refusal line 2026-12-16, how it was said 2026-12-16 · reviewed by the owner: not yet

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
├── src/wav.rs       the WAV read and checked, a refusal's reason; silence told; one level; the padding for speech
├── src/voices.rs    the voices' file: read, written, the closest voice
├── src/tone.rs      how it was said, as numbers: rate, pauses, pitch, loudness
├── src/engine.rs    the seam: two questions, "what was said" and "whose voice"
├── src/real.rs      today's engines (feature `engines`)
├── src/mic.rs       the microphone, for `teach` only (feature `engines`)
├── src/fake.rs      the fake engine of the tests; it keeps the peak and length of each sound it is given
└── tests/voice.rs   the service started on a free port with the fake, spoken to in HTTP
```

## The three start lines
```text
lorisse-voice serve --model <speech model file> [--listen <address:port>] [--only <name>]... [--seconds <n>] [--same <score>] [--teach-next <name>]
lorisse-voice teach <name> --model <speech model file>
lorisse-voice hear <file.wav> --model <speech model file>
```
Each also takes `--voice-model <file>` and `--voices <file>`, when they are not beside the speech model.

- **serve**: loads both models once, prints `listening on http://<address>` then `known voices: <names>`, and answers until it is stopped.
- **serve --teach-next `<name>`**: the same, and it prints `waiting to learn a voice: ...`. The first sound of eight seconds or more becomes one more voice print under the name, added to the voices' file as `teach` adds it; that sound gets no text. The name need not be taught yet, and may be given to `--only` too.
- **teach**: Enter starts, Enter stops; a phrase of twenty seconds or so (eight at least) said at the machine's microphone becomes a voice print kept under the name. Only the voice-print model is loaded; `--model` says where the files sit.
- **hear**: one WAV heard once; the closest voice, its score, the text and how it was said are printed, for a try by hand.

## The routes
| Request | Answer |
|---|---|
| `POST /hear`, the body a WAV | 200, `text/plain; charset=utf-8`, the text heard and nothing else; headers `X-Voice` (the name taught, or `unknown`) and `X-Voice-Score` (two decimals), and how it was said: `X-Voice-Rate`, `X-Voice-Pause`, `X-Voice-Pitch`, `X-Voice-Pitch-Range`, `X-Voice-Loud` (below) |
| the same, nothing said | 200, an empty text, `X-Voice: unknown` |
| the same, with `--only`, another voice | 403, one line that says the voice is another's, no text |
| the same, while another sound is heard | 409, one line: wait |
| not a WAV in the plain format | 400, one line that starts with its reason (`Refused, not 16 kHz: ...`), nothing heard |
| longer than `--seconds`, or a body over 4 MiB | 413, one line that starts with its reason, nothing heard |
| a request it cannot read | 400, one line that starts with its reason |
| the speech model failing on a sound | 500, one line |
| `GET /ready` | 200 `ready` |
| anything else | 404 |

Started with `--teach-next`, until a voice is learned, `POST /hear` answers instead:

| Request | Answer |
|---|---|
| a sound of 8 seconds or more, with speech in it | 200, `Voice learned; the next sound is heard as usual.`, `X-Voice: learned`; no text heard |
| a sound shorter, or silent, or no print drawn from it | 422, one line that starts with its reason (`Not learned, too short to learn: ...`); the next sound is still the one to learn |
| the voices' file cannot be written | 500, one line; the next sound is still the one to learn |

No route, field or header asks for a learning: only the start line does.

## One level, and a short sound
- **One level**: a sound read and not silent is brought to one level before either hearing, so a tablet held far or set low is heard as one held close: every sample is multiplied by one gain that takes the sound's peak to 0.9 of full scale, raised 20 times at most. Silence is told on the sound as it came, and is never raised. A voice learned (`--teach-next`, `teach`) is learned from the sound at that level too, and `hear` does the same. The line of numbers keeps the sound's own peak and mean, and says the gain.
- **A short sound**: a sound under 1.1 seconds gets silence at its end up to 1.1 seconds, for the speech hearing only; the voice hearing gets it at its own length. A sound under 0.3 seconds is silence and is heard by neither. The speech model is said to give no text under a second; the code of today's speech model (whisper.cpp, in `whisper-rs-sys` 0.15.0) refuses only under 100 ms, so the padding is a safety, not a proven need.

## How it was said
With the text of a sound heard (accepted, or open without `--only`), five numbers say how it was said. They name no mood and judge nothing: they are for comparing a person with themself over time, weeks of their own sounds making their usual.

| Header | The number | Example |
|---|---|---|
| `X-Voice-Rate` | characters of the text per second of speech (the sound less its pauses), one decimal | `14.2` |
| `X-Voice-Pause` | the part of the sound that is pause, from 0 to 1, two decimals | `0.18` |
| `X-Voice-Pitch` | the median of the voice's fundamental, in Hz, whole | `118` |
| `X-Voice-Pitch-Range` | how much it moved: from its 10th to its 90th percentile, in semitones, one decimal | `3.4` |
| `X-Voice-Loud` | the mean level of the speech parts as the sound came, in dB of full scale, whole | `-27` |

Each is a bare number, or `-` when it cannot be told (no text for the rate, too little voiced for the pitch). A refused voice, a silence, a voice learned, a refusal get none of them. The line of numbers carries them after the outcome, with the count of pauses and their own time:

```text
sound 4.2 s, peak 0.03, mean 0.01, gain x20.0, score 0.71, accepted, rate 14.2, pause 0.18 (3), pitch 118 Hz ±3.4 st, loud -27 dB, voice 38 ms, speech 912 ms, tone 4 ms, 64 chars
```

## Teach a voice through a device
1. Start `serve` with `--teach-next <name>` (and `--only <name>` as usual, if wanted).
2. On the device, say twenty seconds or so in a normal voice and send it as one sound; the answer says `Voice learned`.
3. Speak as usual: from the next sound the voice is known through that device's microphone. Starting again without `--teach-next` keeps the print, which is in the voices' file.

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
- `--only` takes names taught, or the name of `--teach-next`: another name not in the voices' file stops the program at its start. `--teach-next` is given once at most. A voice's name is 1 to 40 letters, digits, `-` or `_`; in `X-Voice`, a byte that is not printable ASCII is written `%XX`.
- Silence, told before any engine runs: a sound under 0.3 s, or never above 1 % of the full scale. The speech model answering an empty text counts as nothing said too.
- Whose voice is asked first; with `--only`, a voice refused is never turned into text. A voice print that cannot be drawn (a sound too short for it) counts as `unknown`, score 0.
- One sound at a time for the whole program. A request has 30 seconds to arrive whole; a head over 16 KiB is refused.
- Every answer: `Connection: close`, `Cache-Control: no-store`, `X-Content-Type-Options: nosniff`.
- One level: the peak brought to 0.9 of full scale, the gain at most 20 (a sound at a peak of 0.045 or less reaches 0.9 x 20 x its peak, not 0.9); a gain under 1 for a sound louder than 0.9. The padding for the speech hearing: up to 1.1 seconds (17,600 samples).
- The printed lines: the two at the start (three with `--teach-next`), then `<method> <path> <code> <n> ms` a request (`- -` for one it could not read); never a sound, a text or a name. `hear` prints its text, and the gain: it is a try by hand, not the service.
- The line of a refusal: after the line of a request answered 400, 413 or 422, one more line, `refused:` and one reason, then the bytes received, then, when the WAV's header could be read, the format found and its seconds:
  ```text
  POST /hear 400 0 ms
  refused: not 16 kHz; 76844 bytes; 48000 Hz, 1 channel(s), 16 bits, 0.8 s
  ```
  The reasons, a closed list: `empty body`, `not a WAV`, `not 16 kHz`, `not one channel`, `not 16 bits` (also a WAV of decimal numbers), `cut or damaged`, `too long` (413), `too large` (413, a body over 4 MiB or a head over 16 KiB: neither the bytes nor the format, the body is not read), `unreadable request` (400, a request that is not HTTP as read here: no bytes, no format), and while a voice is to learn (422) `too short to learn`, `silent`, `no voice print`. The answer's own line starts with the same reason: `Refused, not 16 kHz: ...`, `Not learned, silent: ...`. Never a byte of the sound.
- The line of numbers: after the line of a `POST /hear` whose sound was read and not told to wait (and after its `refused:` line, for a 422), one more line:
  ```text
  sound 4.2 s, peak 0.03, mean 0.01, gain x20.0, score 0.71, accepted, voice 38 ms, speech 912 ms, 64 chars
  ```
  The seconds; the peak and the mean (the root of the mean square) of the sound as it came, each a part of full scale; the gain it was brought to one level with, one decimal (`x1.0` for silence); the closest voice's score, `-` when none is taught or no print could be drawn; `accepted` or `refused` (with `--only`), `open` (without), `silence`, or `learned` / `not-learned` while a voice is to learn; for a sound heard, how it was said (above); the milliseconds of the voice hearing and of the speech hearing (0 when not run), then, for a sound heard, of the numbers of how it was said (`tone <n> ms`); the count of characters of the text. A quiet microphone shows a low peak and mean, a voice not known a low score, a slow model a long speech time.
- How it was said, computed in `src/tone.rs` on the sound as it came (before the level's gain), after the speech hearing and only when it answered; no model, no second pass of the speech model:
  - frames of 10 ms, each a level in dB of full scale (digital silence -100). The quiet level is 30 % of the way from the 10th percentile of the frames' levels to their 90th; when the two are under 10 dB apart, no frame is quiet.
  - a pause: 30 quiet frames or more in a row (300 ms), at the sound's start and end too. `pause` is the pauses' frames over all the frames; the count is printed in the line, not given as a header.
  - `rate`: the characters of the text (trimmed, spaces counted) over the seconds of the frames not in a pause; `-` with no text. Words per second are not given: the seam (`src/engine.rs`) returns the text alone, and today's speech model is run without the time of each word.
  - `pitch`: the sound brought to 8 kHz (each two samples averaged), frames of 40 ms every 10 ms whose middle is not quiet, each searched by YIN from 60 to 400 Hz (the normalised difference's first dip under 0.15, refined between its neighbours); a frame with no dip is unvoiced. Fewer than 10 voiced frames: `-`. The median in Hz; the range is twelve times the base-2 logarithm of the 90th percentile over the 10th.
  - `loud`: the root of the mean square of the frames not quiet, in dB of full scale.
- Built without the feature `engines`, the program checks the models are there, then says it cannot hear and stops.
