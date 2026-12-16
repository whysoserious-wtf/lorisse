# page — contract

> written by Lorisse 2026-12-15 · reviewed by the owner: not yet

Human file; format: `docs/contract_spec.md`. Stage design: the clause ids may still change. A first slice, built on the owner's go of 2026-12-15, to put a page of his own in front of an agent held to one subject.

## 1. Role

A small program that serves one page on the machine it runs on: the person writes a sentence, the program gives it to one script, and shows what the script answers.

## 2. Does and does not

- Serves one page, with a line to write in and the conversation above it.
- Runs the script named at its start, once a sentence, and shows its answer.
- Tells the script whether a sentence opens a conversation or goes on with one.

Does not:

- Know what the script starts, nor what that may reach → the script, which belongs to whoever installs the program, and is checked there.
- Reach the person's memory → Lorisse, started by the script.
- Carry the page beyond the machine → whoever starts the program: a private network, never this program.
- Turn a voice into text → the person's keyboard, or an engine of theirs.

## 3. Depends on

Nothing else from the repository, and no library: the language's own.

## 4. The page

We want one page a person opens and talks in, that asks nothing of anyone else.

- **C-4.1** The program serves one page: a title given at its start, the sentences and the answers of the conversation in order, a line to write in, and a way to start a new conversation.
- **C-4.2** The page fetches nothing from elsewhere: no script, no font, no picture from another address.
- **C-4.3** An answer is shown as text. Whatever it holds, nothing of it is run or drawn as a part of the page.

## 5. A sentence

We want a sentence to reach the script as words and as nothing else.

- **C-5.1** For each sentence the program runs the script named at its start, with two words of its own: whether the sentence opens a conversation or goes on with one, and the conversation's identifier, which the program made.
- **C-5.2** The sentence is given to the script as its input, never as a part of the line that starts it. Nothing a sentence holds changes what is run, and an identifier the program did not make is refused.
- **C-5.3** One sentence is answered at a time: a second one sent while the first runs is refused in one line.
- **C-5.4** A script that has not ended within the time set at the program's start, two minutes when none is set, is stopped, and the page says so.
- **C-5.5** What the script prints is the answer. A script that ends on an error gives one line that says it failed, and nothing of what it printed.

## 6. Where it answers

We want the program to add no door: it answers where it was told to, to its own page, and keeps nothing.

- **C-6.1** The program listens on the address given at its start and on no other; with none given, on the machine's own address only, so nothing reaches it from outside the machine.
- **C-6.2** A sentence is taken only from the page the program served: a request that does not come from that page is refused, so another page open in the person's browser cannot speak for them.
- **C-6.3** It answers its page and a sentence, and nothing else: any other request gets the answer for a thing that is not there, and a request over the size set is refused.
- **C-6.4** It keeps nothing: no file is written, and no sentence nor answer is logged.

## 7. The voice

We want the person to speak instead of typing, with one large button, and to see what was understood before it counts. The sound goes to an engine of theirs, through a script, as a sentence goes to the agent.

- **C-7.1** With a script to hear named at its start, the page shows one large button beside the line to write in. Without it there is no button, and nothing of the voice.
- **C-7.2** The button records from one touch to the next, and stops by itself after one minute. The page shows that it is recording, and that it is waiting for the text.
- **C-7.3** The sound is given to the hearing script as its input, in one plain format the page makes itself; what the script prints lands in the line to write in, after what is already there. It is never sent by itself: the person sends it, or corrects it first.
- **C-7.4** A hearing script that says the voice is not the person's gives one line that says so, and nothing lands in the line. Any other failure, or a script past its time, gives one line too; the line to write in still works.
- **C-7.5** A sound is taken only from the page the program served, as a sentence is (C-6.2), up to a size of its own. The program keeps no sound: none is written, none is logged.

## 8. Several apps

We want one program to serve every app of a folder: each its own view, its own data and its own scripts, and a home that lists them. An app is a folder; adding one adds no program.

- **C-8.1** Started with a folder of apps instead of one script, the program serves each app of that folder under the app's own name, and at the root a home that lists the apps by their titles, and nothing else. A folder is an app when it holds its declaration; any other folder is not served.
- **C-8.2** An app's view is its own files, served as they are, and only the files of its view: a path that leaves it is refused. Its data are served the same way, to read only: the program never writes them, and always gives them as they are now.
- **C-8.3** A view gets the line to write in, the conversation and the voice by including one script the program serves. The app then takes a sentence and a sound as themes 5 and 7 say, with the scripts its own declaration names and those of no other app. An app whose declaration names no script has no line, and one that names no script to hear has no button.
- **C-8.4** A sentence or a sound for an app is taken only from that app's own view: the page of another app, or the home, cannot speak to it. A conversation belongs to the app that opened it.
- **C-8.5** One sentence at a time for each app: an app that is answering does not hold another back.
- **C-8.6** The declarations are read once, at the start. An app whose declaration cannot be read, or names a script that is not there, is left out, and the program says which and why when it starts; the other apps are served.
- **C-8.7** A view loads only what the program serves: the browser is told to refuse every other address, for the home and for each app.

## 9. Behaviour

| Situation | Reaction |
|---|---|
| the script named at the start is not there | the program does not start, and says which path |
| an empty sentence | nothing is run; the page stays as it is |
| a sentence while another runs | one line that says to wait; nothing is run |
| the script ends on an error, or is stopped for its time | one line that says so; the conversation can go on |
| a request from another page, or for another path | refused; nothing is run |
| the button touched while the browser refuses the microphone | one line that says so; the line to write in still works |
| a sound while another is being heard | one line that says to wait; nothing is run |
| a folder of apps and a script both named at the start | the program does not start, and says to choose |
| a folder of apps with no app in it | the program starts; the home says there is none |
| an app's declaration that cannot be read | that app is left out, named at the start; the others are served |
| a path that leaves an app's view or its data | the answer for a thing that is not there |
| a sentence for an app sent from another app's page | refused; nothing is run |

## 10. Wanted, not promised yet

- the answer shown as it comes
- a part of the page the script can draw in

## 11. Non-goals

- an account, a password, several people: one person, one page, behind a network that is theirs
