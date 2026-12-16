# voice — contract

> written by Lorisse 2026-12-15 · reviewed by the owner: not yet

Human file; format: `docs/contract_spec.md`. Stage design: the clause ids may still change. It makes a part of the owner's trial of 2026-12-12, which heard his voice and knew it was his. The speech model is a choice of the README, not of this page: a better one replaces it without a clause changing.

## 1. Role

A program on the person's own machine that turns a sound into text, and says whose voice it is.

## 2. Does and does not

- Hears one sound given to it over the network it listens on, and answers the text.
- Knows the voices it was taught, and tells another voice apart.

Does not:

- Decide what the text means, nor send it anywhere → whoever asked: a page's hearing script.
- Reach the person's memory → Lorisse.
- Carry itself beyond the machine → whoever starts it: a private network, never this program.

## 3. Depends on

A speech model and a voice-print model, files on the machine, named at its start. Nothing else from the repository.

## 4. A sound to a text

We want what the person said, as text, fast enough to feel like talking.

- **C-4.1** Given a sound in one plain format (a WAV, 16 kHz, one channel, 16 bits), the program answers the text heard, as plain text and nothing else.
- **C-4.2** With the text it says whose voice it heard, by the name it was taught, or that it knows none, and how sure it is.
- **C-4.3** One sound is heard at a time: a second one given meanwhile is refused in one line.
- **C-4.5** A quiet sound is heard as a loud one: before it is heard, a sound is brought to one level, so a microphone held far or set low gives the same text and the same voice as one held close. A sound refused says why in its printed line, in one plain word, never with a byte of it.
- **C-4.6** With the text it gives how it was said, as numbers and nothing more: how fast, how much of the sound was pause, how high the voice and how much it moved, how loud. It names no mood and judges nothing: whoever reads the numbers compares them with the same person's usual ones.
- **C-4.4** A sound longer than the time set, or that is not in the plain format, is refused in one line; nothing is heard.

## 5. Whose voice

We want another person speaking near the microphone to file nothing.

- **C-5.1** A voice is taught once, at the machine, from a phrase said aloud under a name. It is kept as numbers, never as sound.
- **C-5.2** Started for some names, the program gives the text only when the voice is one of them. Another voice gets a refusal that says so, and no text.
- **C-5.3** Started for no name, it gives the text for any voice, and still says whose it is.
- **C-5.4** Started to learn a name from the next sound, the program takes the first sound it is given as one more print of that voice, kept as numbers under the name, gives no text for it and says in its answer that the voice was learned; from the sound after, it answers as usual. So a voice is taught through the microphone it will be heard through. Only the start can ask for it: no request can teach a voice. A sound too short to learn from is refused, and the next one is still the one to learn.

## 6. Where it answers

We want the person's voice to go to their own machine and stay there.

- **C-6.1** The program listens on the address given at its start and on no other; with none given, on the machine's own address only.
- **C-6.2** It keeps no sound and no text: none is written, none is logged.
- **C-6.4** For each sound it prints one line of numbers and plain words: how long the sound was and how loud, the score of the closest voice, whether the voice was accepted, how long each of the two hearings took, how long the text is. Never the text, never a name, never the sound. With these lines the person can tell a microphone that is too quiet from a voice that is not known from a model that is slow.
- **C-6.3** It answers a sound, and a question on whether it is ready, and nothing else.

## 7. Behaviour

| Situation | Reaction |
|---|---|
| a model named at the start is not there | the program does not start, and says which file |
| a sound with nothing said in it | an empty text, and no voice named |
| a voice it was not started for | a refusal that says the voice is another's; no text |
| a sound while another is heard | one line that says to wait |

## 8. Wanted, not promised yet

- a second person's voice taught and told apart from the first, tried with the owner's wife
- the text as it comes, while the person still speaks

## 9. Non-goals

- recording, keeping or replaying what was said
