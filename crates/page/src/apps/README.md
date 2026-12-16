# apps — every app of a folder, under its name, and a home that lists them

> written by Lorisse 2026-12-16 · reviewed by the owner: not yet

The part of `lorisse-page` started by `--apps <folder>` in place of `--ask`. It reads each app's declaration once, serves each app's view and data as files under the app's name, a home at the root, and the script a view includes to get the line, the conversation and the voice; a sentence and a sound go to that app's own scripts, as the page's own do.
What it promises: `CONTRACT.md`. How that is checked: `VALIDATION.md`.

## The words
- **an app**: a direct subfolder of the folder of apps that holds `app.yaml`; its name is the folder's.
- **the declaration**: `app.yaml`, one `key: value` a line.
- **the view**: the app's `view/` folder, its files served as they are.
- **the data**: the app's `data/` folder, served to read, never written.
- **the talk script**: `/_lorisse/talk.js`, the one line a view adds to get the line and the button.
- **the view's token**: one per app, given only to a request from that app's own view.

## The folder layout
```text
src/apps/
├── mod.rs           the three modules below
├── declaration.rs   reads the folder and each app.yaml, once; an app served or left out, with why
├── files.rs         a request's path to a file inside view/ or data/, or none; the content types
├── site.rs          the routes: the home, the views, the data, the talk script, each app's turns
├── talk.js, talk.css   the talk script and its style, made from the page's own code
└── (tests)          crates/page/tests/apps.rs: a folder of apps built in a temporary place
```
An app's folder:
```text
<apps>/cave/
├── app.yaml         the declaration
├── view/            index.html and what it loads
└── data/            what the view reads, written by others
```

## The flow
```text
browser ─▶ site::route ─▶ home | talk.js | files::resolve ─▶ a file of view/ or data/
view's talk.js ─▶ /<app>/_talk (its Referer) ─▶ token ─▶ /<app>/new, /ask, /hear ─▶ the page's turns ─▶ the app's script
```
1. **declaration::load**: at the start, every subfolder with `app.yaml`, in the order of names; one printed line an app served, one an app left out with its reason.
2. **site::route**: `GET /` the home; `GET /_lorisse/talk.js` and `talk.css`; `GET /<app>/_talk`; `POST /<app>/new`, `/<app>/ask`, `/<app>/hear`; `GET /<app>/data/<path>` the data; `GET /<app>/<path>` the view. Anything else: 404.
3. **files::resolve**: each segment decoded; an empty one, `.`, `..`, a `\`, a `:` or a control character refuses the path; the path resolved, links followed, must stay inside the folder; a folder gives its `index.html`.
4. **from the view**: `_talk` and every POST need a `Referer` whose origin passes as an `Origin` would, and whose path is inside `/<app>/`; then the POSTs check the app's own token and origin, as the page does.

## The API
- **the owner**: one folder an app, with `app.yaml`, `view/`, `data/`.
- **a view**: `<script src="/_lorisse/talk.js"></script>`, once, anywhere in its page.
- **the talk script**: `GET /<app>/_talk` gives `{"token":"…","line":true|false,"button":true|false}`; then `POST /<app>/new`, `POST /<app>/ask` (as the page's `/say`), `POST /<app>/hear`, each with `X-Page-Token`.
- **the scripts**: as the page's (`crates/page/README.md`, The API).

```text
lorisse-page --apps /home/me/apps --listen 127.0.0.1:8787 --title "Mes apps"
cargo test -p lorisse-page
```

The keys of `app.yaml`:

| Key | Value |
|---|---|
| `title` | needed: the text of the home's link |
| `ask` | the script a sentence goes to; none: no line |
| `hear` | the script a sound goes to; none: no button |
| `seconds`, `hear_seconds` | their times, 1 to 86400; none: `--seconds`, `--hear-seconds` |
| `see`, `write`, `modules` | read by others: accepted, never read here |

## Chosen, not promised
The choices of this build, for whoever works on the code. The contract does not promise them: another choice can be made later without the contract changing.
- `app.yaml`: `#` comments on their own line only; a value may sit in one pair of `"` or `'`; a key given twice, an unknown key, a line without `:`, a missing or empty `title`, a script that is not a file, a time out of range: left out. A relative script is taken from the app's folder.
- A name: 1 to 40 of `a-z`, `0-9`, `-`. A `hear` without an `ask` gives no button and no `/hear`: the text heard lands in the line.
- The printed lines: `app <name> served at /<name>/`, `app <name> left out: <why>`, before `listening on http://<address>`; then the page's line a request.
- Content types: html, css, js, json, svg, png, jpg, webp, woff2, txt; anything else `application/octet-stream`. `/<app>/data/` hides a `view/data/` folder.
- Every answer shown (home, talk script, view, data): `Content-Security-Policy: default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data: blob:; connect-src 'self'; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'`, and `Referrer-Policy: same-origin`; with the page's headers of every answer.
- With `--origin`, every GET answers only under an allowed host or the address bound, as the page does.
- The talk script takes its app from the first segment of the page's path, sends `referrerPolicy: "same-origin"`, adds `talk.css` itself, and builds a `<section id="lorisse-talk">` at the end of `<body>`: New conversation, the conversation, the waiting line, the voice line, the field, Send, the 72 px button.
- `--hear` with `--apps` is refused: each app names its own.
- The guess while recording, as the page's: the sound so far posted to `/<app>/hear` once the last guess has answered and 1.5 seconds have passed since it left, none before 1 second of sound; shown after the field's text in `.lt-guess`, the field read-only meanwhile.
