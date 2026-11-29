---
name: recall-notes
description: How to find and read what the Muninn knowledge base already knows (`search`, `read`, `context`, `find`, `project`) before assuming context about a project, person or preference.
---
# Recalling from Muninn

Muninn is a folder of Markdown notes with an index. Look here before assuming anything about a
project, a person, a decision or a preference, and before saying "I don't know". Everything below
only reads.

A note is named by its path (`food/coffee.md`), its permalink (`main/food/coffee`), a `memory://`
URL or its exact title; any of them works as `identifier`. `project` can be left out: the server
holds one.

## 1. Search

`search` with `query`, ranked best first.

- **In plain words** for a question: the default mode (hybrid, when the server has embeddings)
  matches by meaning, so "how strong should the coffee be?" finds "1:16 coffee to water".
- **Exact words** for names, error messages, identifiers: `mode: "text"`. Quote a phrase to require
  it as written; `AND`, `OR`, `NOT` combine terms; `tag:name` matches a tag. Accents do not matter.
- **Narrow** with `path` (a folder), `note_types` (`["meeting"]`), `filters` on frontmatter
  (`{"status": "active"}`, `{"due": {"$lt": "2026-12-01"}}`), `since` (`"7d"`, `"last week"`, a date),
  or `items: ["observation"]` with `categories: ["decision"]` for facts of one kind across all notes.
- **No query** lists what the filters match: every decision this week, every active project.
- `lines: 1` returns the matching lines of each hit with a line around them, like grep;
  `identifier` searches inside one note.
- `mode: "title"` or `mode: "permalink"` match those fields, with `*` globs.

Try two or three phrasings before concluding the base has nothing. Superseded facts may rank lower
but are still there: check dates and categories before reporting one as current.

## 2. Read

`read` with `identifier`. A long note need not be read whole:

- `section: "Decisions"` returns one heading's section (`"Auth/Decisions"` for a nested one,
  `"Decisions[1]"` for the second of that name).
- `start_line` and `end_line` return a range; line numbers count the whole file, the same as the
  `lines` results.
- `max_tokens` cuts the note to a budget at a section or paragraph boundary.
- `include_content: false` returns only the metadata and the checksum, which a later change takes
  as `expected_checksum`.

## 3. Follow the links

`context` with `identifier` returns the note, its observations and the notes its relations
reach, both ways, up to `depth` hops (1 to 5). Use it to gather the background of a subject.
`compact: true` returns only the shape of the graph, to pick what to read; `since: "30d"` keeps only
the related notes changed lately.

## Other ways in

- `find`: files by name (`name: "*meeting*"`) or by frontmatter (`filters`); `fields` returns only
  those frontmatter values, a quick table.
- `list`: one folder, subfolders first.
- `project` with `command: "recent"`: what changed lately.
- `man`: this server's manual, one page per tool.

## Answering

Say which notes the answer came from (title or path), and when they were updated if it matters.
If the notes disagree, say so instead of picking one silently. If the base has nothing, say that
plainly.
