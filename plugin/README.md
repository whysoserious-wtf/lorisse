# Lorisse

![Lorisse](icon.svg)

A memory that is yours, in files you can read.

You talk with Claude as usual. When something matters (a decision, a date, what a person told you), Lorisse files it by itself, as a plain text file in a folder on your own machine, and tells you in one line. Later you ask "what do I know about the boiler?" and it finds it, reads it, and follows it to what it is linked to.

- **Yours**: plain files in your folder, readable without Lorisse. Nothing leaves your machine unless you turn sync on, and then only to a repository of your own.
- **Safe to try**: every change is one step in the folder's history, and "undo that" takes it back.
- **Quiet**: you write once which tools may run without asking; Lorisse's own do.
- **Small apps of your own**: say "make me an app for my books" and Lorisse writes, in plain words, what the app will do; on your yes she builds it as a page of yours, from what she remembers and nothing else. No code to read.
- **Set up once**: a page of yours says who you are and how you like to be answered; say "Lorisse" or "plop" and the conversation starts from it.

It runs where Claude can start a program on your machine: the Code tab and Cowork. A plain chat cannot reach it.

It also runs in a cloud session of the Claude app, from your phone with your computer off: open the session on the repository that holds your memory, and Lorisse reads it there, with nothing to set, also when the app copies that repository one folder below the place the session starts. With sync on, what you file there goes to your repository's main branch, and your other machines have it at their next sync.

## What it does on your machine

Everything, said plainly, so you can check it.

- **It runs one program**, shipped in this plugin for Windows, macOS and Linux (`server/`, started by a small launcher that picks the one for your machine). Claude starts it as a local server that gives it Lorisse's tools. The same program is run before a tool call of Claude's to check it against your own rules: pass, ask you, or refuse.
- **It runs `git`**, and only inside your memory folder, to keep the history of every change.
- **It writes in your memory folder**, and nowhere else but one small file in your home folder, `.lorisse-folder`, that remembers where your memory folder is.
- **It sends nothing by itself.** The program opens no network connection. If you turn sync on, `git` sends your memory to the remote you set for that folder, a repository of your own, and brings back what your other machines filed there.
- **Outside your memory folder it reads only a file you ask it to keep** with a memory, or to bring in. It never returns what you marked confidential.

The program is built from the public source by GitHub, never by hand: [github.com/whysoserious-wtf/lorisse](https://github.com/whysoserious-wtf/lorisse). What each part promises is written in its `CONTRACT.md` there, and checked by tests at every change. MIT licence.

Install and first steps: [lorisse.ai](https://lorisse.ai)
