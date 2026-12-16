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
- **C-7.6** While the button records, the page shows in the line what was heard so far, as a guess, told apart from the person's own text; the line cannot be typed in meanwhile. At the stop the text of the whole sound takes the guess's place, and the line is the person's again. A guess that fails says nothing and changes nothing: only the hearing at the stop can refuse a voice or say it failed.

## 8. Behaviour

| Situation | Reaction |
|---|---|
| the script named at the start is not there | the program does not start, and says which path |
| an empty sentence | nothing is run; the page stays as it is |
| a sentence while another runs | one line that says to wait; nothing is run |
| the script ends on an error, or is stopped for its time | one line that says so; the conversation can go on |
| a request from another page, or for another path | refused; nothing is run |
| the button touched while the browser refuses the microphone | one line that says so; the line to write in still works |
| a sound while another is being heard | one line that says to wait; nothing is run |

## 9. Wanted, not promised yet

- the answer shown as it comes
- a guess that hears only what is new: today each guess hears the whole sound again, three seconds a guess past thirty seconds of talk (the owner's word of 2026-12-16: "optimiser, on ne réécoute pas tout")
- a part of the page the script can draw in

## 10. Non-goals

- an account, a password, several people: one person, one page, behind a network that is theirs
