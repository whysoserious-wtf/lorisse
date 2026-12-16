# apps — contract

> written by Lorisse 2026-12-16 · reviewed by the owner: not yet

Human file; format: `docs/contract_spec.md`. Stage design: the clause ids may still change. Built on the owner's go of 2026-12-16: his apps run on his own server, each a folder.

## 1. Role

The part of the page's program that serves every app of a folder, each under its own name, and a home that lists them.

## 2. Does and does not

- Serves each app's view and its data as files, and a home with one link an app.
- Gives a view the line to write in, the conversation and the voice, by one script the view includes.
- Runs, for an app, the scripts that app's own declaration names.

Does not:

- Take a sentence to a script, time it, or hear a sound → `page`, whose clauses on a sentence, on where it answers and on the voice hold for each app.
- Write an app's data → whoever the app's owner starts for that, never this program.
- Know what an app's scripts start, nor what that may reach → the scripts, checked where the app is installed.

## 3. Depends on

`page`. Nothing else from the repository, and no library.

## 4. Several apps

We want one program to serve every app of a folder: each its own view, its own data and its own scripts, and a home that lists them. An app is a folder; adding one adds no program.

- **C-4.1** Started with a folder of apps instead of one script, the program serves each app of that folder under the app's own name, and at the root a home that lists the apps by their titles, and nothing else. A folder is an app when it holds its declaration; any other folder is not served.
- **C-4.2** An app's view is its own files, served as they are, and only the files of its view: a path that leaves it is refused. Its data are served the same way, to read only: the program never writes them, and always gives them as they are now.
- **C-4.3** A view gets the line to write in, the conversation and the voice by including one script the program serves. The app then takes a sentence and a sound as `page` says, with the scripts its own declaration names and those of no other app. An app whose declaration names no script has no line, and one that names no script to hear has no button.
- **C-4.4** A sentence or a sound for an app is taken only with what the program gave that app's own view: the home, another app's page as it was written, and a page of another site cannot speak to it. A conversation belongs to the app that opened it. The views of one folder trust each other: a view written on purpose against another app of the same folder is not stopped, and apps that must not trust each other are served by two programs.
- **C-4.5** One sentence at a time for each app: an app that is answering does not hold another back.
- **C-4.6** The declarations are read once, at the start. An app whose declaration cannot be read, or names a script that is not there, is left out, and the program says which and why when it starts; the other apps are served.
- **C-4.8** One app of the folder can be named at the start as the home: the root then shows that app's view in place of the plain list, and the app stays served under its own name too. A home named that is not an app of the folder keeps the program from starting, and it says so.
- **C-4.9** A view can ask the program for the list of the apps served, their names and their titles and nothing else, so a home can draw the list its own way.
- **C-4.10** In the part a view gets to talk in, an answer writes itself, a few letters at a time, and a touch on it shows it whole at once. Only the last sentence and its answer are shown until the person asks for the conversation; the part stays at the bottom of the view and never covers it whole.
- **C-4.11** The part to talk in is Lorisse herself: her eye is the one thing to touch to talk, it changes colour to say she listens, she looks for the answer, she writes, she is done, and one short line beside it says the same in words. No other button is needed to talk.
- **C-4.12** What she heard writes itself in the line, a few letters at a time, as an answer does. Sending while she listens is one gesture: the listening stops, the text of the whole sound joins what was in the line, and the sentence leaves; a voice refused or a hearing that failed sends nothing and says so.
- **C-4.13** While she listens, the line says so, with a caret that shows, from the first instant. What was heard only grows on the screen: a word shown is taken back only when two hearings in a row agree on another, and the line is never made shorter while the person talks; the hearing at the stop is the text that counts and may correct the whole. Nothing she waits for can hold her for ever: a hearing or a stop that does not end in its time is given up, said in one line, and the next touch on her eye listens again.
- **C-4.7** A view loads only what the program serves: the browser is told to refuse every other address, for the home and for each app.

## 5. Behaviour

| Situation | Reaction |
|---|---|
| a folder of apps and a script both named at the start | the program does not start, and says to choose |
| a folder of apps with no app in it | the program starts; the home says there is none |
| an app's declaration that cannot be read | that app is left out, named at the start; the others are served |
| a path that leaves an app's view or its data | the answer for a thing that is not there |
| a sentence for an app sent from another app's page | refused; nothing is run |

## 6. Wanted, not promised yet

- the tokens of each sentence, by app, kept where the owner can read them
- a file or a photograph sent from a view

## 7. Non-goals

- writing an app's view or its data: the program serves, others write
