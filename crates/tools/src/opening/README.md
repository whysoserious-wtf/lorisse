# opening — the word that starts a conversation

> written by the cut pass 2026-11-28 · reviewed by the owner: not yet

`plop` opens Lorisse as the person set it up: their own intro, else the plugin's, each repository's own intro, then the state of the memory and one line on its sync (synced first through `sync` when the person made it automatic, and what arrived said), the services their rules already rule, the last day the journal was written, one line on what waits for a tidy-up when something does (`keeping`'s `tidy`, its four first kinds only), and the rules of keeping. The instructions the program gives the Claude app when it connects live here too, so that every text Claude reads says the same of filing. So does `rule`, which writes the person's answer in their rules; its promises are the guard's (`crates/guard`, part 6).
What it promises: `CONTRACT.md`. How that is checked: `VALIDATION.md`.

## The words

- **intro**: the page `intro.md` at the root of the memory folder, the person's own word on how Lorisse works for them.
- **the rules of keeping**: the last lines of `plop`, what is filed by itself and how.

## The folder layout

```text
opening/
├── mod.rs        plop, the intro's lines, the rules of keeping, the instructions, the state of the memory
├── news.rs       what is new since this machine last heard: the entries read, the version kept in the home folder
├── news.txt      the entries, compiled in: one line a version, `<version>: <one or two sentences>`
└── rules.rs      what plop says the person's rules rule; rule, through the guard's writer and one commit of the store
```

## Chosen, not promised

The choices of this build, for whoever works on the code. The contract does not promise them: another choice can be made later without the contract changing.
- The version last announced: one line, the version, in `.lorisse-news` in the home folder (`LORISSE_HOME`, else the person's own), beside `.lorisse-folder`. `start` writes it when it makes a new folder; `plop` writes it after it speaks, or when nothing was kept and the machine knew no memory folder.
- A machine with nothing kept that remembers a folder, or whose setting names the folder of the call and that folder holds a memory, is taken to have last heard 0.8.0.
- The paragraph comes after the line on sync (and what arrived) and before the person's rules; three entries at most, newest first, then a line naming `https://lorisse.ai/nouveautes/` when more were left out.

## The tools

| Tool | It takes | It gives |
|---|---|---|
| `plop` | nothing | your intro (the page `intro.md` at the root of your folder), each repository's own `intro.md`, then the state: the folder, its repositories, how many memories and people, the five filed last; one line on sync, and what arrived when it is automatic; then the services your rules already rule; after the journal's day, "to tidy: N, the oldest waiting since <day>" when something waits |
| `rule` | a service, its tools, and pass, ask or never | the rule written in your `rules.yaml`, one commit; what the file now says for that service |
