# page — one page on the machine, each sentence given to one script

> written by Lorisse 2026-12-15 · reviewed by the owner: not yet

`lorisse-page` is a small program, the standard library only, that serves one page on the machine's own address. The person writes a sentence there; the program gives it to the script named at its start and shows what the script prints, as text. Whoever installs it starts it, with a script of theirs.
What it promises: `CONTRACT.md`. How that is checked: `VALIDATION.md`.

## The words
- **the script**: the program named by `--ask`, run once a sentence; it alone knows the agent.
- **a sentence**: what the person sends from the page; it reaches the script on its input only.
- **a conversation**: an identifier, a UUID the program makes when the page asks for one.
- **the token**: a number made at the start, carried by the page it serves; a request without it is not from the page.
- **one turn**: one sentence runs at a time, for the whole program.

## The folder layout
```text
page/
├── Cargo.toml          two programs: lorisse-page, and the stand-in script of the tests
├── src/main.rs         reads the start line, starts the server
├── src/options.rs      the start line and its defaults
├── src/server.rs       binds, one thread a connection; the routes, the token, the origin, the turn
├── src/http.rs         reads one request, writes one answer, closes
├── src/ask.rs          runs the script for a sentence, with its time
├── src/random.rs       the token and the identifiers
├── src/page.html       the page: its style and its code inside it
├── src/test_script.rs  page-test-script: echoes, sleeps or fails, for the tests
└── tests/page.rs       the program started on a free port, spoken to in HTTP
```

## The flow
```text
browser ─▶ http::read_request ─▶ server::route ─▶ token, origin, conversation, turn ─▶ ask::run ─▶ the script
                                                                                                    │
browser ◀── text/plain: the answer, or one line ◀──────────────────────────────────────────────────┘
```
1. **http::read_request**: one request, whole within 10 seconds; a head over 16 KiB or a body over 64 KiB is refused (413), a request it cannot read gets 400.
2. **server::route**: `GET /` the page; `POST /new` a conversation's identifier; `POST /say` a sentence. Anything else: 404.
3. **token, origin**: `POST /new` and `POST /say` carry `X-Page-Token`. Without `--origin`, an `Origin` header, when sent, must be `http://` or `https://` followed by the request's `Host`; with `--origin`, `Origin` must be sent and be one of them, and `GET /` answers only under their hosts or the address bound. Otherwise 403 (404 for the page), nothing run.
4. **ask::run**: `<script> new <id>` or `<script> continue <id>`, as a list of arguments, no shell; the sentence on its input, closed after it; its output read whole.
5. **the answer**: code 0, the output (200). Another code: one line (502). Past the time: the script is killed, one line (504). A second sentence meanwhile: one line (409).

## The API
- **the person's browser**: `GET /`; then the page's own code calls `POST /new` and `POST /say`.
- **`POST /say`**: the body is the sentence, UTF-8; headers `X-Page-Token`, `X-Conversation: <id>`, `X-First: yes|no`.
- **the script**: two arguments, `new` or `continue`, then the identifier; the sentence on standard input; the answer on standard output; exit code 0 for an answer; its standard error goes nowhere.

```text
lorisse-page --ask <path> [--listen <address:port>] [--title <text>] [--seconds <n>] [--origin <scheme://host[:port]>]...
lorisse-page --listen 127.0.0.1:8787 --ask /home/me/runners/cave-page/ask.sh --title "La cave"
cargo test -p lorisse-page
```

It listens on the machine only; a private network's own tool (for one, `tailscale serve`) carries it to the person's devices. Behind such a proxy, name the address the person opens with `--origin`, once for each (compared without a trailing slash, capitals ignored); the proxy's `Host` is then not compared, and a page reached under another name gets no token:

```text
lorisse-page --listen 127.0.0.1:8787 --ask /home/me/runners/cave-page/ask.sh --title "La cave" --origin https://lorisse-vps.example.ts.net
```

## Chosen, not promised
The choices of this build, for whoever works on the code. The contract does not promise them: another choice can be made later without the contract changing.
- `--listen`: `127.0.0.1:8787`; `--title`: `Lorisse`; `--seconds`: 120, from 1 to 86400; `--origin`: none.
- With `--origin`, `GET /` reads `X-Forwarded-Host` when there is one, else `Host`; it is answered when that is the address bound exactly, or its host (port left aside) is one of the origins' hosts.
- Randomness: on Linux, `/dev/urandom`; on Windows and macOS, or when `/dev/urandom` cannot be read, the standard library's randomly keyed hasher (`RandomState`) over a counter and the time.
- The token: 256 bits in hexadecimal, in the page's `<meta name="page-token">`; identifiers: version 4 UUIDs, kept in memory while the program runs.
- Every answer: `Connection: close`, `Cache-Control: no-store`, `X-Content-Type-Options: nosniff`. The page: a `Content-Security-Policy` that lets it reach its own address only.
- Codes: 400 unreadable or empty sentence, 403 not from the page or an unknown conversation, 404, 409 busy, 413 too large, 502 the script failed or did not start, 504 its time ran out.
- The printed lines: `listening on http://<address>` at the start, then `<method> <path> <code>` a request (`-` for a request it could not read).
- The page: the field takes several lines; Enter sends, Shift+Enter makes a line; it asks for a conversation at its first sentence after a load or after New conversation; `X-First` is `no` once a sentence has reached the script.
- A program `page-test-script` is built with it, for the tests only; it is never started by `lorisse-page` unless named by `--ask`.
