# keeping — the memory kept true, and the journal

> written by the cut pass 2026-11-28 · reviewed by the owner: not yet

`change` corrects a memory or a person, `retire` puts aside a memory that no longer holds, with its reason, and `journal` writes the time and a text at the end of a day's page. Each is one commit when the folder is under git. The folder also holds what `read`, `search` and `plop` say of a retired memory and of the journal's pages, and `tidy`, which says what waits for a tidy-up and changes nothing.
What it promises: `CONTRACT.md`. How that is checked: `VALIDATION.md`.

## The words

- **retired**: a memory that no longer holds, kept with its reason, never deleted.
- **a day's page**: the journal's page of one day, `journal/2026-11-27.md`.
- **a finding**: one thing that waits for a tidy-up, found by a rule of the store (`crates/store/src/tidy.rs`); the four first kinds are a debt, the others a comfort.
- **a note line**: a line of a piece's text that starts with `- ` and a day, `- 2026-12-01: called`, as `note` writes it.

## The folder layout

```text
keeping/
├── mod.rs        change, retire, journal; what read says of a retired memory; a day's page read and named
└── tidy.rs       tidy: the call read, the findings said; plop's line of it
```

## Chosen, not promised

The choices of this build, for whoever works on the code. The contract does not promise them: another choice can be made later without the contract changing.
- Every threshold is a named constant of `crates/store/src/tidy.rs`: 30 days (`WAITING_DAYS`), eight notes (`MOST_NOTES`), 80 characters (`LONGEST_TITLE`), the kinds that wait (`WAITING_KINDS`, none: the folder's `kinds` says of none that it waits), and a bank number's shape (`BANK_PART`, 11 to 30 characters after its four first, `BANK_DIGITS`, ten digits at least). Five findings by default and twenty at most are `SHOWN` and `MOST_SHOWN` of `tidy.rs` here.
- A date that passed is read in the header field `due` and as a whole date in the title (`YYYY-MM-DD` or `DD/MM/YYYY`); the other dated fields (`created`, `updated`, `date`, `captured`, `sorted`) say when something was done, not a date to come.
- Only what `search` shows is weighed: memories, people, tags and the journal's pages; a task never. A capture of the inbox is named by its number and its day, never its title. A title holding a bank number is said with the number replaced.
- `skip` leaves numbers out of the lines, never out of the counts.

## The tools

| Tool | It takes | It gives |
|---|---|---|
| `change` | a memory or a person, and what to replace: its text, its title, its kind, its tags | the piece corrected, as one commit; what is not named stays; `undo` brings back what it said before |
| `retire` | a memory, a reason, and the memory that takes its place if there is one | the memory marked retired with its reason, as one commit; nothing is deleted: it is still read, and comes last in a search |
| `journal` | a text; a day and a repository if wanted | the time and the text added at the end of that day's page (`journal/2026-11-27.md`), today unless a day is named, as one commit. `read` takes a day and gives its page |
| `tidy` | if wanted, a limit (1 to 20), numbers to leave out, one kind (`bank`, `date`, `waiting`, `inbox`, `twice`, `grown`, `long`, `untagged`, `link`) | at most five findings, one line each: the number, the repository, the title, what was found and its fact; then each kind's count in all. Nothing is written |
