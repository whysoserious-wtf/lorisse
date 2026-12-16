# apps — every app of a folder, under its name, and a home that lists them

> written by Lorisse 2026-12-16 · reviewed by the owner: not yet

The part of `lorisse-page` started by `--apps <folder>` in place of `--ask`. It reads each app's declaration once, serves each app's view and data as files under the app's name, a home at the root (the plain list, or one app named by `--home`), the list of the apps for a view to draw, and the script a view includes to get the line, the conversation and the voice; a sentence and a sound go to that app's own scripts, as the page's own do.
What it promises: `CONTRACT.md`. How that is checked: `VALIDATION.md`.

## The words
- **an app**: a direct subfolder of the folder of apps that holds `app.yaml`; its name is the folder's.
- **the declaration**: `app.yaml`, one `key: value` a line.
- **the view**: the app's `view/` folder, its files served as they are.
- **the data**: the app's `data/` folder, served to read, never written.
- **the talk script**: `/_lorisse/talk.js`, the one line a view adds to get the line and her eye.
- **the view's token**: one per app, given only to a request from that app's own view.
- **the home app**: the app named by `--home`; the root sends the browser to its view.
- **the part to talk in**: what the talk script builds, fixed at the bottom of the view.

## The folder layout
```text
src/apps/
├── mod.rs           the three modules below
├── declaration.rs   reads the folder and each app.yaml, once; an app served or left out, with why
├── files.rs         a request's path to a file inside view/ or data/, or none; the content types
├── site.rs          the routes: the home, the list of apps, the views, the data, the talk script, each app's turns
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
browser ─▶ site::route ─▶ home (list, or redirect to the home app) | apps.json | talk.js | files::resolve ─▶ a file of view/ or data/
view's talk.js ─▶ /<app>/_talk (its Referer) ─▶ token ─▶ /<app>/new, /ask, /hear ─▶ the page's turns ─▶ the app's script
```
1. **declaration::load**: at the start, every subfolder with `app.yaml`, in the order of names; one printed line an app served, one an app left out with its reason. With `--home`, **site::check_home** then stops the program, before it listens, when the name is not an app served.
2. **site::route**: `GET /` the home (the list, or a redirect to `/<home>/`); `GET /_lorisse/apps.json`; `GET /_lorisse/talk.js` and `talk.css`; `GET /<app>/_talk`; `POST /<app>/new`, `/<app>/ask`, `/<app>/hear`; `GET /<app>/data/<path>` the data; `GET /<app>/<path>` the view. Anything else: 404.
3. **files::resolve**: each segment decoded; an empty one, `.`, `..`, a `\`, a `:` or a control character refuses the path; the path resolved, links followed, must stay inside the folder; a folder gives its `index.html`.
4. **from the view**: `_talk` and every POST need a `Referer` whose origin passes as an `Origin` would, and whose path is inside `/<app>/`; then the POSTs check the app's own token and origin, as the page does.

## The API
- **the owner**: one folder an app, with `app.yaml`, `view/`, `data/`.
- **a view**: `<script src="/_lorisse/talk.js"></script>`, once, anywhere in its page.
- **the talk script**: `GET /<app>/_talk` gives `{"token":"…","line":true|false,"button":true|false}`; then `POST /<app>/new`, `POST /<app>/ask` (as the page's `/say`), `POST /<app>/hear`, each with `X-Page-Token`.
- **the scripts**: as the page's (`crates/page/README.md`, The API).
- **the start line**: `--home <app>`, with `--apps` only: the root then answers a redirect to `/<app>/`, which keeps the view's relative paths right; the app stays served under its name. A name that is not an app served, or `--home` without `--apps`: the program does not start, one line on its error output.
- **the list of apps**: `GET /_lorisse/apps.json` gives `[{"name":"…","title":"…"}, …]`, one an app served, in the order of the names; nothing else of a declaration.
- **the part to talk in**: fixed at the bottom of the view, a box centred in it, dark whatever the device's theme. At its left, Lorisse's eye, 72 px, the site's own: a touch starts the recording, the next stops it. Under the eye, one short line in French that writes itself letter by letter, and the eye's colours, say her state: "parler" at rest (the site's eye), "j'écoute…" orange while recording, "je cherche…" while a sound or a sentence waits for its text or answer, "j'écris…" blue while the answer writes, "voilà." green a moment, then rest. A refusal or a failure is said in the line beside it, and the eye goes back to rest. An app with no script to hear still shows the eye, as her face, with no word at rest; a touch on it does nothing. At the right of the eye, the person's last sentence on one line and the last answer, a few lines with a fade; the control "toute la conversation" opens the whole conversation above, scrolling inside the part, and folds it again. An answer writes itself with a thin cursor; a touch on it shows it whole at once, and so does a system set to less motion. What she heard writes itself the same way: each guess, then the text of the whole sound, which lands in the line. While she listens, the line says "j'écoute…" in the muted tone until a first word shows, and a caret blinks after the last letter heard; what was heard only grows: a word shown changes only when two hearings in a row agree on another, and the stop's hearing replaces everything. A wait that does not end in its time is given up, one line says "Je n'ai pas eu de réponse : rien n'est parti.", the line keeps what it held, and the next touch on her eye listens again. A long press of two seconds on her state line shows, in place of the answer, the last twenty events of the part, one short line each (the time, what happened, a code and milliseconds), never a word said or heard; a touch closes them. Send while she listens stops the recording, waits for the hearing and sends the line with the text added, in one gesture; a refusal or a failure sends nothing and the line keeps what it held. A touch on the line, or on the guess, while she listens stops the same way as her eye, sends nothing and gives the line back, focused. A sentence sent empties the line at once. The line starts on one line and grows with its text up to a third of the screen. The lines of a refusal or a failure: as before. Nothing is kept in the browser.

```text
lorisse-page --apps /home/me/apps --home accueil --listen 127.0.0.1:8787 --title "Mes apps"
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
- The talk script takes its app from the first segment of the page's path, sends `referrerPolicy: "same-origin"`, adds `talk.css` itself, and builds a `<section id="lorisse-talk">` at the end of `<body>`: "toute la conversation" and New conversation, the conversation (folded), her eye and its state line beside the last sentence and answer and the voice line, the field, Send. The eye is built element by element (`span.cb-eye` and its quarters, core, pupil), a `button` when the app hears, a `span` when it does not; nothing of an answer is ever written as HTML. The words of the states and the eye's label ("Parler à Lorisse") are French, as the mock-up's; the other labels are as before. The English lines "Recording…", "Waiting for the text…" and "The agent is answering…" are gone: the eye's states say them.
- The home: `302 Found` with `Location: /<app>/`. A `--home` naming an app left out says its reason in the line. `apps.json`: `application/json`, under the policy and the headers of every answer, `<`, `>` and `&` of a title written as `\u` escapes.
- The part to talk in: `position: fixed; left: 0; right: 0; bottom: 0`, a gradient from the page's dark background, `overflow-x: hidden`, no element wider than `100vw`, `touch-action: manipulation` on all of it, `-webkit-text-size-adjust: 100%`, the text at 19 px (the field too, over the 16 px under which a phone zooms on focus); inside, a box (`.lt-box`) at most 820 px wide, centred by `margin: 0 auto`, at most 90 % of the screen's height; the whole conversation at most 50 % of it; the last answer at most 4 lines (6em), the fade a mask at its bottom, its top, or both, as there is more; the last sentence cut by `text-overflow: ellipsis`. The script adds the part's height to the body's own bottom padding, kept up to date as the part changes size.
- The writing: 2 letters every 24 ms, counted as characters, not bytes, into the last answer and its line in the conversation together; the last answer follows the end while it writes; a touch on either shows the whole and goes back to its start. `prefers-reduced-motion: reduce`, read when the answer comes: whole at once, and the cursor stops blinking. The label "toute la conversation" is in French, the owner's word; the other labels are as before.
- The colours: the mock-up's (`--cb-bg` `#07111a`, the box `#0d1a26`, blue `#4cc9f0`, orange `#ffb703`, pink `#ff5c8a`, green `#3ddc97`), set on the part only, `color-scheme: dark`; no light theme. The eye's states, as the mock-up's `look()`: rest as on the site (blue quarter breathing, orange quarter faint); listening, the four quarters orange and pulsing; looking, the first blue and the three others pink, pulsing; writing, four blue; done, four green for 1.4 s. The state line writes 2 letters every 24 ms, whole at once with less motion asked, which also stops the eye's blink and pulses.
- `--hear` with `--apps` is refused: each app names its own.
- One writing step (`writer`) for an answer, a guess and the text of the whole sound: 2 letters every 24 ms; a new text that starts like the one written goes on from there, one that differs goes back to the first letter that differs. The loop only sets text; following the end (scroll, fade) runs at most once a frame, in `requestAnimationFrame`.
- Send while she listens: the guess still writing and the text of the whole sound are put whole, not written, as the sentence leaves at once; the eye goes from listening to looking, then to the answer. Every sentence leaves by one function, which empties the line at once and gives it back if the conversation could not begin.
- Every stop (her eye, the line, Send, the minute) first clears the minute's timer and the guesses' ticker, stops the microphone's tracks and puts the eye back; a context that will not close, or a stop that breaks, still ends with every flag reset, so the next touch on her eye records again. The stop waits for a guess in flight (one at a time, 1.5 s apart), then posts the whole sound.
- The times of the waits (C-4.13): the audio context's close 1 s, then the stop goes on; a guess in flight at the stop 3 s, then it is dropped (its request aborted, a late answer ignored); a guess's own request 8 s; the microphone asked 10 s (a stream given later is stopped at once); the resampling of the whole sound 5 s; the hearing of the whole sound the app's `hear_seconds` plus 5 s when `_talk` gives `hear_seconds`, else 35 s (today's `_talk` does not give it: 35 s). Every request of the recording has its `AbortController`. The microphone is asked again at each recording, so its light goes out between two. `voiceBusy` is reset in a `finally` of the start and of the stop. A wait given up that ends the recording's turn (the microphone, the resampling, the hearing) says "Je n'ai pas eu de réponse : rien n'est parti."; the others (the close, a guess) only go in the events.
- What she heard, merged by words (`mergeHearing`, pure, its cases in `MERGE_CASES`): words split on white space, compared without case and without the punctuation at their ends; the settled words are the longest common beginning of the last two hearings, kept, shown in the field's tone; one is replaced in place only when two hearings in a row agree on another word there; after them, the newest hearing's words in the guess's tone, unless it has fewer words than shown, which then stay. The writer of what she heard never goes back: letters changed inside what is shown are put at once, only the new ones are written. "j'écoute…" in `.lt-listening` (muted) until a first letter; the caret `.lt-caret`, orange, blinks even with less motion asked, and goes at the stop.
- The events: in memory only, the last 20, gone at reload; each `HH:MM:SS` and one of: start, guess sent, guess answered (code, ms), stop asked by her eye, the line, Send or the minute, wait given up (microphone, close, guess, guess at the stop, sound, hearing), hearing answered (code, ms), sentence sent, answer received (code, ms). To open them: press her state line (the short line under her eye) two seconds; a touch on them closes them. The state line cannot be selected, so a long press on a tablet opens no menu.
- The bottom part, steady: the last sentence's line, the answer's four lines and the voice's line are reserved from the start, empty or not; the guess shows in a box of the field's height and scrolls inside it; the field grows on typing and when a text lands, up to a third of the visible height; the body's padding is set only when the part's height changed. With `window.visualViewport`, the part is lifted (a `transform`) to the visible bottom when the screen's keyboard opens, and its limits follow the visible height (`--lt-visible`); without it, the fixed bottom. While a sentence waits, the field is read-only, not disabled, and a touch on Send keeps the focus in it, so a tablet's keyboard does not close and reopen.
- The guess while recording, as the page's: the sound so far posted to `/<app>/hear` once the last guess has answered and 1.5 seconds have passed since it left, none before 1 second of sound; shown after the field's text in `.lt-guess`, the field read-only meanwhile.
