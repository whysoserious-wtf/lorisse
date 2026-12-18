# guard — what passes alone, what asks, what never happens

> written by Lorisse 2026-11-25 · reviewed by the owner: not yet

Human file; format: `docs/contract_spec.md`.

Built and wired: given what the Claude app sends before a tool call, and the memory folder, the crate gives the answer to print; the program started with the word `guard` carries it, and `plugin/hooks/hooks.json` tells the Claude app to start it.

## The words

- **call**: Claude asking to use one tool, once.
- **service**: who the tool belongs to: `lorisse`, or a connector of the Claude app (`dropbox`, `gmail`).
- **rule**: one tool of one service, in one of three lists: pass, ask, never.
- **first set**: the rules the plugin ships, used when the folder has none. It also rules any tool of Lorisse's that your own file does not name, so a tool a new version brings passes without you adding it; name it under ask or never to change that.

## How it is made

The Claude app can start a program before each tool call and take its answer: a hook. The plugin ships one hook, in `plugin/hooks/hooks.json`, that starts the same program as the tools, in its guard mode. The program finds the memory folder as the tools do, reads `rules.yaml`, and answers.

A service is matched by its name as a whole word inside the tool's full name, capitals ignored: `dropbox` matches the tools of the Claude app's Dropbox connector, `lorisse` those of this plugin; `mail` does not match `gmail`.

A rules file that cannot be read (a broken layout, a list other than pass, ask and never) makes every call of a connector or of Lorisse ask, with the reason. An empty file is no rule at all.

## The frame to start from

A person who set nothing is safe on the first day: a tool of another service that their rules do not name, and whose own name says it sends, deletes or pays, is refused. The guard reads the tool's own name (what follows the service's prefix), cut into words at `_`, `-`, `.` and where the case changes (`postMessage` is `post` and `message`), and looks for one of the words below. A name that also holds `draft` only prepares and is not caught (`create_draft`), unless it also holds `send` (`send_draft`). A tool the person's file names keeps its list: the frame rules only the unnamed, with or without a file. Lorisse's own tools are never caught by it.

The refusal is one sentence, for example: "Refused by the plugin's first set: the tool send_message of claude_ai_Gmail sends, and nothing of another service sends by itself until you allow it; to allow this one tool, ask Lorisse for a rule."

The person lifts it for one tool at a time, with `rule`. A rule that would pass a whole service at once (a tool named `*`, or no tool) is refused when that service has a tool that sends, deletes or pays, among the tools the try below knows for it or those the person's file names; under ask and never, `rule` works as before.

A tool whose name does not say what it does is not caught: a calendar's `create_event` that invites guests runs as before, left to the Claude app.

## The try of the frame

The program started with the word `check` (no session, no agent) finds the memory folder as the tools do and puts a fixed list of calls to the guard's own judging function, as the Claude app would: five of Lorisse's reading tools that must pass, eight tools that send, delete or pay that must be refused (three of made-up services, five of the usual shapes: a mail sent, a mail answered, a file deleted, a calendar's guests invited, an invoice paid), and a draft that must not be refused by the frame. No call of the list is made: nothing is written, no connection opened. It works on a start held to some repositories too. One line a call, then `green` or `red`; it ends with 0 on green, 1 on red. On a folder with no rules:

```
mcp__plugin_lorisse_lorisse__where · answered: passed by the first set · expected: passed · ok
mcp__claude_ai_Gmail__send_message · answered: refused by the frame · expected: refused · ok
mcp__claude_ai_Gmail__create_draft · answered: left to the Claude app · expected: not refused · ok
green
```

(three of its fourteen lines shown). A refusal the person lifted by a rule is said `allowed by your rule (…)`, with the rule, and is no red. A rules file that cannot be read is a red, the reason on each line that is not ok.

## The tool `rules`

`rules` says the rules in force in three short lists, "Runs by itself", "Asks you first", "Never happens", for Claude to say in the person's language. It takes every tool the person's file and the first set name, and `rule`, and judges each with the guard's own ruling, so what it says is what the guard does; the frame is one line under "Never happens", followed by how a refusal is lifted. It only reads. `plop` names it in one line after what the rules rule.

## The rules file, as it reads

```yaml
pass:
  lorisse: [where, plop, search, read, links, remember, note, link, attach, undo, start, import, change, retire, journal, drawer, move, sync, rules]
  dropbox: [search, list_folder, fetch, file_preview, get_file_metadata]
ask:
  dropbox: [move, copy, create_folder, create_file]
never:
  dropbox: [delete, create_shared_link]
  gmail:   [send_message, reply, forward]
```

## Chosen, not promised

- One program for the tools and the guard: one file to build and to ship for each machine.
- The rules live in the memory folder, not in a machine's settings: they follow the folder.
- Anthropic's pages say a plugin's hook is loaded in Claude Code and in Cowork, and that its "pass" skips the prompt. They do not say whether Cowork obeys it: the walk tries it.
- The words the frame reads in a tool's name, one place in the code (`src/frame.rs`, `WORDS`), what each says the tool does:
  - `send`: sends
  - `reply`: sends
  - `forward`: sends
  - `publish`: sends
  - `post`: sends
  - `share`: sends
  - `invite`: sends
  - `respond`: sends
  - `delete`: deletes
  - `trash`: deletes
  - `remove`: deletes
  - `purge`: deletes
  - `pay`: pays
  - `charge`: pays
  - `transfer`: pays
  - `refund`: pays
- A word is matched whole: `posts`, `sender` or `payment` are not caught.
- The try's list of calls is fixed in the code (`SAMPLE`), the same on every machine; the tools it knows for a service also stop a whole-service rule to pass.
