# apps — validation

> written by Lorisse 2026-12-16 · reviewed by the owner: not yet

Human file; format: `docs/contract_spec.md`.

| Last run | Where it stands | Waiting on |
|---|---|---|
| never by you | Built and green in its own tests on Windows: the program started on a free port with a folder of apps the test builds, spoken to in HTTP, with the stand-in script. Not yet tried with a browser, nor on the server. | Lorisse's try, then the steps by hand she writes. |

This part is validated two ways:

- **By the gate**: the program is started with a folder of apps built in a temporary place (two apps, one that is not, and broken declarations) and spoken to in HTTP, with the stand-in script as each app's scripts. Promise by promise, it is in the table at the end.
- **By hand**: the steps come after Lorisse's try with a browser and a real view; she writes them here. What the talk script draws in a view, and the recording, are checked by hand only: the script cannot run in a test. The guess shown while recording (`page`'s C-7.6) is seen only by hand, on a device, by the owner. How the part to talk in looks and how an answer writes itself (C-4.10), and her eye with its colours and its line (C-4.11), are seen only by hand, by the owner; what she heard writing itself and Send while she listens (C-4.12), only by hand, by the owner, on his tablet; the line that says she listens, the text that only grows and the waits given up (C-4.13), only by hand, by the owner, on his tablet: the gate reads the script and its style as text, it cannot watch them run. To see what happened during a try: a long press of two seconds on her state line, the short line under her eye, shows the last twenty events; a touch closes them.

## For the gate: one row a promise

For the gate, which checks that each promise of the contract has one row here, and for the assistant; nothing here is yours to read.

| Clause | What is checked | Automated | By hand |
|---|---|---|---|
| C-4.1 | the home lists both apps by their titles, as text, and nothing of the folder without a declaration, which is not served; one printed line an app served | 2 checks · output | after Lorisse's try |
| C-4.2 | a view's files and a data file come back byte for byte with their types, a folder gives its index; a data file changed is served changed without a restart and never written; `..`, an encoded `..`, an absolute path, a drive, a backslash and a link out of the view (skipped with a line where no link can be made) are not found | 4 checks · output | — |
| C-4.3 | the talk script and its style served, the script holding the line, the conversation, the button and nothing that writes HTML; each app's line and button as its declaration says; a sentence and a sound run the app's own scripts with its own time; no line, no button: their routes not found, nothing run | 3 checks · output | the line and her eye in a view, after Lorisse's try |
| C-4.4 | a sentence or a sound sent with another app's token, from the home, from another app's page, from a path climbing out, from another origin, or with no page named: refused, nothing run; another app's conversation refused; the token not given to another page; with `--origin`, every GET under a foreign host not found | 3 checks · input | — |
| C-4.5 | one app sleeping on a sentence: another app answers at once, a second sentence for the first gets one line | 1 check · output | — |
| C-4.6 | each broken declaration (unknown key, no title, a line not `key: value`, a script or a hearing script not there, a time out of range, a wrong name) left out, named with its reason at the start, its view not found; the others served; a declaration changed after the start changes nothing | 2 checks · output | — |
| C-4.8 | a home named: the root sends the browser to that app's view, under an allowed host only with `--origin`, and holds no list; the app still answers under its name, with its files and its talk; another app still served; a home that is no app (a folder without a declaration, a name not there, an app left out, which says its reason) and `--home` with `--ask` do not start, one line said, nothing printed on the output; `--home` taken by the start line | 3 checks · output | the home's view seen at the root, by the owner |
| C-4.9 | the list: the apps served, by name and title in the order of the names, and nothing of a folder without a declaration nor of an app left out; only the two keys; a title's `<` and `>` escaped; the headers of every answer; under a foreign host with `--origin`, not found | 2 checks · output | — |
| C-4.10 | the talk script and its style, read as text: two letters every 24 ms, the cursor, the less-motion wish read, a touch that puts the whole answer, the control "toute la conversation" that opens and folds, room added at the bottom of the page; nothing that writes HTML, nothing kept in the browser; the part fixed at the bottom, at most 820 px wide and centred, the conversation at most half the screen, the last sentence cut with an ellipsis, a fade, the dark colours | 1 check · output | how the part looks and writes, seen only by hand, by the owner |
| C-4.11 | the talk script and its style, read as text: her eye built element by element (its quarters, core, pupil), a button when the app hears and a plain face when it does not, the touch on it that records; the five state words and each state shown; the state line written as text, letter by letter; nothing that writes HTML, no other button drawn for the voice, nothing loaded from elsewhere, nothing kept; the mock-up's dark colours and no theme by the device; the guards against a zoom (touch, text size, no element wider than the screen, the part from edge to edge with a centred box) | 1 check · output | her eye, its colours and its line while talking, seen only by hand, on his tablet, by the owner |
| C-4.12 | the talk script and its style, read as text: one writing step for an answer, a guess and the text of the whole sound, which goes on from the letters already written and reads no layout; Send while she listens stops, waits for the hearing and only then sends, never on a refusal or a failure; every sentence sent empties the line at once and back to one line, given back if nothing left; a touch on the line or the guess while she listens stops without sending; every stop clears the timers, stops the microphone and resets every flag; the heights reserved, the line's limit of a third of the screen, the part kept above the keyboard with a fallback | 4 checks · output | seen only by hand, on his tablet, by the owner |
| C-4.13 | the talk script and its style, read as text: "j'écoute…" in the muted tone and a caret from the start of a recording, the caret blinking with less motion asked and gone at the stop; a pure merge of hearings by words, its rules read in its source and its table of cases checked against them (never shorter, a settled word changed only on two agreeing hearings, a shorter hearing kept); the stop's hearing replaces all; a steady writer that never goes back; each wait with its time, every request of the recording with an `AbortController`, a finally that frees the voice, the line said when a wait is given up; the events kept twenty, opened by a long press, and no event carrying what was said or heard. The merge's cases are not run: no script runs in the gate | 4 checks · output | seen only by hand, on his tablet, by the owner |
| C-4.7 | the home, a view's page, its style, a picture and a data file carry the policy: the program's own address, inline code, `data:` and `blob:` for pictures and fonts, no other address; the page's headers kept | 2 checks · output | — |
| C-7.6 of `page` | the talk script: the guess's class in `talk.css` and used by the script; posts to the app's one hearing route and no new one, no new header; a guess that fails says and changes nothing; the stop waits for the guess and its answer takes the guess's place; the field read-only while recording. The guess itself cannot run in a test | 1 check · output | the guess seen only by hand, on a device, by the owner |
| Behaviour | a folder of apps and a script both named: the program does not start and says to choose | 2 checks · output | — |
| Behaviour | a folder with no app: the program starts, the home says there is none | 1 check · output | — |
| Behaviour | a declaration that cannot be read: left out, named at the start, the others served | 1 check · output | — |
| Behaviour | a path that leaves the view or the data: not found, nothing of what is outside | 1 check · output | — |
| Behaviour | a sentence for an app sent from another app's page: refused, nothing run | 1 check · input | — |

## Run log

| Date | Who | Steps | Verdict | Notes |
|---|---|---|---|---|
