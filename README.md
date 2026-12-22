<h1 align="center">Openlit - Local LLM Desktop App for Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-06b6d4?style=flat" alt="Version 2026"></p>

<p align="center"><i>Openlit - local LLM, GGUF models, OpenAI-compatible server, Windows chat app</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Openlit on Windows, reference page banner" width="100%"></p>

<h2 align="center">Grab the Installer</h2>

<p align="center">
  <a href="https://kesemenov.github.io/openlit/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## The user

A freelance technical writer who has run Openlit on a Windows 11 desktop for about eight months, using it to draft documentation, redact client material before sending it out, and test prompt ideas against a local endpoint without touching a hosted API.

## Opening question

> Q: What does a normal day with Openlit actually look like for you?
​
Most mornings start in the built-in chat window with a GGUF model loaded from my models folder. I keep a 7B model for drafting and switch to a smaller one when I just need quick rewrites. The model picker in the chat toolbar makes that swap fast, and nothing leaves the machine.

## On the workflow

> Q: How do you start a project in Openlit?

I create a named chat session first and set the system prompt before typing anything else. That system prompt carries my style rules and the client's terminology, so every reply lands close to the tone I need. Starting with the system prompt set is the difference between usable drafts and constant cleanup.

> Q: What happens in the middle of a long working session?

Long threads get slow to read, so I lean on the built-in context controls and start fresh chats with a short summary pasted in. When I want to script something, I point my editor at the OpenAI-compatible server on localhost and test prompts there instead of in the chat panel.

> Q: How do you wrap up and get work out the door?

I export or copy the final answer from the chat, then do the real editing in my own editor. For batch jobs I hit the local server endpoint from a small script and save the responses to files. The chat history and exported text are what I actually deliver.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Bigger models | overrated for drafting |
| System prompts | worth learning early |
| Context length | best kept at defaults |
| Quantization | pick Q4 and move on |
| Chat history | prune it often |

## Closing question

> Q: What would you tell someone starting with Openlit today?

Write your system prompt down in a text file before your first session and reuse it. Most of my early frustration came from retyping instructions into every new chat. One saved prompt file, pasted in at the start, fixed it. Then keep a models folder with clear names so the picker stays readable.

## Notes

Openlit is an independent desktop application; Windows is a trademark of Microsoft Corporation. Model files are distributed by their respective authors under their own licenses. This page is an informal user interview and does not represent the Openlit project.

<!-- m:f12ae5a76b -->
