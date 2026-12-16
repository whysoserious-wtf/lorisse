# page — one page on the machine, each sentence given to one script

> written by Lorisse 2026-12-15 · reviewed by the owner: not yet

`lorisse-page` is a small program, the standard library only, that serves one page on the machine's own address. The person writes a sentence there, or speaks it; the program gives a sentence to the script named at its start and shows what it prints, as text, and gives a sound to the hearing script and puts its text in the field. Whoever installs it starts it, with scripts of theirs.
What it promises: `CONTRACT.md`. How that is checked: `VALIDATION.md`.

## The words
- **the script**: the program named by `--ask`, run once a sentence; it alone knows the agent.
- **the hearing script**: the program named by `--hear`, run once a sound; it turns it into text.
- **a sentence**: what the person sends from the page; it reaches the script on its input only.
- **a conversation**: an identifier, a UUID the program makes when the page asks for one.
- **the token**: a number made at the start, carried by the page it serves; a request without it is not from the page.
- **a turn**: one sentence at a time, and one sound at a time, each on its own.

## The folder layout
```text
page/
├── Cargo.toml          two programs: lorisse-page, and the stand-in script of the tests
├── src/main.rs         reads the start line, starts the server
├── src/options.rs      the start line and its defaults
├── src/server.rs       binds, one thread a connection; the routes, the token, the origin, the turns
├── src/http.rs         reads one request, writes one answer, closes
├── src/ask.rs          runs a script once, with its input and its time
├── src/random.rs       the token and the identifiers
├── src/page.html       the page: its style and its code inside it
├── src/voice.css, voice_line.html, voice_button.html, voice.js   the voice, put in the page only with --hear
├── src/apps/           --apps: a folder of apps and a home; its own three pages
├── src/test_script.rs  page-test-script: echoes, sleeps, fails or hears, for the tests
└── tests/page.rs, tests/apps.rs   the program started on a free port, spoken to in HTTP
```

## The flow
```text
browser ─▶ http::read_request ─▶ server::route ─▶ token, origin, conversation, turn ─▶ ask::run ─▶ a script
                                                                                                   │
browser ◀── text/plain: the answer or the text heard, or one line ◀───────────────────────────────┘
```
1. **http::read_request**: one request; a head over 16 KiB, or a body over 64 KiB (4 MiB for a sound), is refused (413); a request it cannot read gets 400. A sentence must arrive within 10 seconds, a sound within 60.
2. **server::route**: `GET /` the page; `POST /new` a conversation's identifier; `POST /say` a sentence; `POST /hear` a sound, with `--hear` only. Anything else: 404.
3. **token, origin**: every POST carries `X-Page-Token`. Without `--origin`, an `Origin` header, when sent, must be `http://` or `https://` followed by the request's `Host`; with `--origin`, `Origin` must be sent and be one of them, and `GET /` answers only under their hosts or the address bound. Otherwise 403 (404 for the page), nothing run.
4. **ask::run**: the script started directly, its arguments as a list, no shell; its input given, then closed; its output read whole as UTF-8, bytes that are not replaced.
5. **the answer**: code 0, the output (200). Another code: one line (502); for the hearing script, code 3 is another voice (422). Past the time: killed, one line (504). A second sentence, or a second sound, meanwhile: one line (409).

## The API
- **the person's browser**: `GET /`; then the page's own code calls `POST /new`, `POST /say`, `POST /hear`.
- **`POST /say`**: the body is the sentence, UTF-8; headers `X-Page-Token`, `X-Conversation: <id>`, `X-First: yes|no`.
- **`POST /hear`**: the body is the sound, a WAV; header `X-Page-Token`.
- **the script**: two arguments, `new` or `continue`, then the identifier; the sentence on standard input; the answer on standard output; exit code 0 for an answer; within `--seconds`.
- **the hearing script**: no argument; on standard input a WAV of 16 kHz, one channel, 16 bits; the text on standard output; exit code 0 for a text, 3 when the voice is not the person's, any other for a failure; within `--hear-seconds`.
- Both scripts' standard error goes nowhere.

```text
lorisse-page --ask <path> [--listen <address:port>] [--title <text>] [--seconds <n>] [--origin <scheme://host[:port]>]... [--hear <path>] [--hear-seconds <n>]
lorisse-page --apps <folder> [--listen <address:port>] [--title <text>] [--seconds <n>] [--origin <scheme://host[:port]>]... [--hear-seconds <n>]
lorisse-page --listen 127.0.0.1:8787 --ask /home/me/runners/cave-page/ask.sh --title "La cave"
cargo test -p lorisse-page
```

## A folder of apps
`--apps <folder>`, never with `--ask`, serves every app of the folder under its name and a home at `/`; `--title` is the home's, and `--seconds`, `--hear-seconds`, `--listen`, `--origin` hold for every app. An app is a folder with `app.yaml`, `view/` and `data/`; a view adds `<script src="/_lorisse/talk.js"></script>` to get the line and the button. The map is `src/apps/README.md`, its promises `src/apps/CONTRACT.md`.

It listens on the machine only; a private network's own tool (for one, `tailscale serve`) carries it to the person's devices. Behind such a proxy, name the address the person opens with `--origin`, once for each (compared without a trailing slash, capitals ignored); the proxy's `Host` is then not compared, and a page reached under another name gets no token. The microphone needs the page over HTTPS, which the proxy brings:

```text
lorisse-page --listen 127.0.0.1:8787 --ask /home/me/runners/cave-page/ask.sh --title "La cave" --origin https://lorisse-vps.example.ts.net --hear /home/me/runners/cave-page/hear.sh
```

## Chosen, not promised
The choices of this build, for whoever works on the code. The contract does not promise them: another choice can be made later without the contract changing.
- `--listen`: `127.0.0.1:8787`; `--title`: `Lorisse`; `--seconds`: 120; `--hear-seconds`: 30; both from 1 to 86400; `--origin`, `--hear`: none. `--ask` and `--apps` together, or `--hear` with `--apps`: the program does not start.
- With `--apps`, the routes, the policy and the printed lines are the folder's own: `src/apps/README.md`, Chosen, not promised.
- With `--origin`, `GET /` reads `X-Forwarded-Host` when there is one, else `Host`; it is answered when that is the address bound exactly, or its host (port left aside) is one of the origins' hosts.
- Randomness: on Linux, `/dev/urandom`; on Windows and macOS, or when `/dev/urandom` cannot be read, the standard library's randomly keyed hasher (`RandomState`) over a counter and the time.
- The token: 256 bits in hexadecimal, in the page's `<meta name="page-token">`; identifiers: version 4 UUIDs, kept in memory while the program runs.
- Every answer: `Connection: close`, `Cache-Control: no-store`, `X-Content-Type-Options: nosniff`. The page: a `Content-Security-Policy` that lets it reach its own address only.
- Codes: 400 unreadable, empty sentence or empty sound; 403 not from the page or an unknown conversation; 404; 409 busy; 413 too large; 422 another voice; 502 a script failed or did not start; 504 its time ran out.
- The printed lines: `listening on http://<address>` at the start, then `<method> <path> <code>` a request (`-` for a request it could not read).
- The page: the field takes several lines; Enter sends, Shift+Enter makes a line; it asks for a conversation at its first sentence after a load or after New conversation; `X-First` is `no` once a sentence has reached the script.
- The voice: a round button of 72 px with a microphone drawn in SVG, left of the field, above Send under 600 px wide; red while recording; `getUserMedia` and a `ScriptProcessorNode` record, an `OfflineAudioContext` brings it to 16 kHz, the page writes the WAV; recording stops by itself after 60 seconds; the text heard is trimmed, put after the field's text with a space.
- The guess while recording: the sound so far posted to the same `/hear` once the last guess has answered and 1.5 seconds have passed since it left, none before 1 second of sound, checked every 250 ms; the field is hidden behind a read-only line that shows its text, then the guess in the muted colour and italic (`.guess`); the stop waits for a guess in flight, then posts the whole sound.
- A program `page-test-script` is built with it, for the tests only; it is never started by `lorisse-page` unless named by `--ask` or `--hear`.
