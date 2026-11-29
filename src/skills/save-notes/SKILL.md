---
name: save-notes
description: How to record knowledge in Muninn so it can be found again (`edit`, `write`, `move`, `delete`), without duplicating notes or overwriting someone else's edit.
---
# Saving to Muninn

Save what is worth keeping past this conversation: a decision and its reason, a fact learned, a fix
that worked, a preference. Not the conversation itself, and not what the code or the docs already
say.

## 1. Find where it belongs

Search first (`search`, see the `recall-notes` skill). One subject, one note:

- A note on the subject exists: change it with `edit`.
- None exists: create one with `write`.
- A note covers two subjects: add to the one that fits, or split it.

## 2. Write it so it can be found

```markdown
---
title: Coffee brewing
type: note
tags: [coffee]
---

# Coffee brewing

## Decisions
- [decision] Buy a burr grinder before a better kettle #equipment (the grind matters more)

## Related
- relates_to [[Coffee beans]]
```

- **A title that names the subject**: title search and `read` by title depend on it. The title
  comes from the frontmatter, then the `title` argument, then the file name, never from the `#`
  heading.
- **Headings**: search matches section by section, and `read` returns one section.
- **Observations**: `- [category] fact #tag (context)`. Each one is indexed and searchable by
  category; reuse the categories already in use (`decision`, `fact`, `pitfall`...).
- **Relations**: `- relation_type [[Other note]]`; any other `[[link]]` counts as `links_to`. A link to
  a note that does not exist yet resolves once it is written.
- **Frontmatter** beyond `title`, `type` and `tags` is kept and searchable (`status: active`). Use
  `type` for kinds of note there are many of (`person`, `meeting`).

## 3. Change it safely

- **Read before changing**, and pass the checksum `read` returned as `expected_checksum`. If the
  note changed in between, the call fails and nothing is written: read it again and redo the change.
- `edit` changes part of a note and leaves the rest alone: `append` or `prepend` `content`;
  `find_replace` `find_text` (exact, and it must occur `expected_replacements` times, default 1);
  `replace_section`, `insert_before_section`, `insert_after_section` for a `section`; `set_metadata`
  merges `metadata` into the frontmatter.
- `write` creates a note from `identifier` (`"notes/plan.md"`) or `title` plus `directory`. It
  refuses an existing note unless `overwrite: true`; prefer `edit` over replacing a whole note.
- **Repeats**: when the result lists observations "already saved, nearly the same", keep one copy:
  remove the new line, or move the fact to the note it belongs in.
- When a fact stops being true, edit it or mark it (for example `[superseded]`) rather than adding
  a contradicting line elsewhere.

## Moving and deleting

- `move` renames or moves a note (`identifier`) or a folder (`path`) to `destination`; it never
  overwrites, and links by title keep working.
- `delete` only when the user asked. It cannot be undone. On a client that can ask its user,
  the server asks for confirmation first; a refusal comes back as "O usuário não confirmou; nada
  foi alterado": stop, and do not try again unless the user asks. A folder needs `recursive: true`.

## When it cannot be done

- In read-only mode the write tools are absent: say so and give the user the text to save.
- *not found*: find the note with `search`. *already exists*: use `edit` or `overwrite`.
  *find_text occurs N times*: lengthen `find_text` or set `expected_replacements`.
