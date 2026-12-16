# apps — validation

> written by Lorisse 2026-12-16 · reviewed by the owner: not yet

Human file; format: `docs/contract_spec.md`.

| Last run | Where it stands | Waiting on |
|---|---|---|
| never by you | Built and green in its own tests on Windows: the program started on a free port with a folder of apps the test builds, spoken to in HTTP, with the stand-in script. Not yet tried with a browser, nor on the server. | Lorisse's try, then the steps by hand she writes. |

This part is validated two ways:

- **By the gate**: the program is started with a folder of apps built in a temporary place (two apps, one that is not, and broken declarations) and spoken to in HTTP, with the stand-in script as each app's scripts. Promise by promise, it is in the table at the end.
- **By hand**: the steps come after Lorisse's try with a browser and a real view; she writes them here. What the talk script draws in a view, and the recording, are checked by hand only: the script cannot run in a test. The guess shown while recording (`page`'s C-7.6) is seen only by hand, on a device, by the owner.

## For the gate: one row a promise

For the gate, which checks that each promise of the contract has one row here, and for the assistant; nothing here is yours to read.

| Clause | What is checked | Automated | By hand |
|---|---|---|---|
| C-4.1 | the home lists both apps by their titles, as text, and nothing of the folder without a declaration, which is not served; one printed line an app served | 2 checks · output | after Lorisse's try |
| C-4.2 | a view's files and a data file come back byte for byte with their types, a folder gives its index; a data file changed is served changed without a restart and never written; `..`, an encoded `..`, an absolute path, a drive, a backslash and a link out of the view (skipped with a line where no link can be made) are not found | 4 checks · output | — |
| C-4.3 | the talk script and its style served, the script holding the line, the conversation, the button and nothing that writes HTML; each app's line and button as its declaration says; a sentence and a sound run the app's own scripts with its own time; no line, no button: their routes not found, nothing run | 3 checks · output | the line and the button in a view, after Lorisse's try |
| C-4.4 | a sentence or a sound sent with another app's token, from the home, from another app's page, from a path climbing out, from another origin, or with no page named: refused, nothing run; another app's conversation refused; the token not given to another page; with `--origin`, every GET under a foreign host not found | 3 checks · input | — |
| C-4.5 | one app sleeping on a sentence: another app answers at once, a second sentence for the first gets one line | 1 check · output | — |
| C-4.6 | each broken declaration (unknown key, no title, a line not `key: value`, a script or a hearing script not there, a time out of range, a wrong name) left out, named with its reason at the start, its view not found; the others served; a declaration changed after the start changes nothing | 2 checks · output | — |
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
