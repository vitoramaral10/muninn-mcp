# Changelog

Notable changes, newest first. Versions follow [Semantic Versioning](https://semver.org). From 0.3.0 on,
[release-please](https://github.com/googleapis/release-please) writes each release's entry from the
`feat:` and `fix:` commits; the earlier entries follow [Keep a Changelog](https://keepachangelog.com).

## [0.3.1](https://github.com/vitoramaral10/muninn-mcp/compare/v0.3.0...v0.3.1) (2026-12-21)


### Bug Fixes

* **notes:** keep notes intact under concurrent and broken writes ([303adb4](https://github.com/vitoramaral10/muninn-mcp/commit/303adb4ca385dc15401ae590198bf921b8f8dc42))
* **notes:** keep notes intact under concurrent and broken writes ([097a58d](https://github.com/vitoramaral10/muninn-mcp/commit/097a58d0ad0648443781661ab758c9bb1c171b5f))

## [0.3.0] - 2026-11-30

### Added
- MCP 2026-07-28: a client that can ask its user (form elicitation) is asked to confirm, through
  `input_required`, before `delete` removes a note or a folder; a refusal deletes nothing. Clients
  without elicitation, and older protocol versions, work as before.
  The answer counts only with the `requestState` the server sealed for that question (HMAC, 10
  minutes): an accept sent without being asked, carried to another note or expired makes the
  server ask again, and a malformed answer is an invalid_params error.
- `server/discover` and `tools/list` say they may be cached for an hour by anyone (`ttlMs`, `cacheScope: public`);
  the server's title is `Muninn`.
- MCP skills (`io.modelcontextprotocol/skills`): two guides built into the binary and served as
  `skill://` resources: `recall-notes` (search and read before assuming) and `save-notes` (record
  knowledge without duplicates or lost edits). Listed in `skills/list` and `resources/list`, public
  for an hour.
- MCP tasks (`io.modelcontextprotocol/tasks`): the extension is declared and `tasks/get`,
  `tasks/update` and `tasks/cancel` are served, ready for a long tool. No tool runs as a task yet:
  they all answer well within a client's timeout.

### Changed
- **BREAKING**: the tools lose the `mem_` prefix and are named by what they do: `search`, `read`,
  `write`, `edit`, `move`, `delete`, `list`, `find`, `context`, `project`, `schema` and `man`.
  Clients already namespace tools by server (`mcp__muninn__search`), so the prefix only repeated it.
  Instructions, prompts and allowlists that name `mem_*` tools must be updated; manual pages are
  now `search(3)` and so on.
- Bad arguments (two targets at once, a section command without `section`) are a tool error with the
  message, like any other failure, instead of a JSON-RPC invalid_params error.
- `rmcp` 3.12 at least: it rejects calls to capabilities the server did not declare and hardens skill URIs.

## [0.2.2] - 2026-11-15

### Security
- YAML front matter is parsed with `yaml_serde`, maintained by the YAML Organization, instead of `serde_yaml_ng`
  and its unmaintained `unsafe-libyaml` (RUSTSEC-2024-0449).
- The documentation site builds with Vite 6.4 and esbuild 0.25, clearing the Vite 5 and esbuild 0.21 advisories.

## [0.2.1] - 2026-11-15

### Security
- The bundled SQLite is now 3.54.1 (`rusqlite` 0.43), which fixes RUSTSEC-2026-0459 (CVE-2026-119375).
- `rmcp` 3.10, which fixes RUSTSEC-2026-0462.

## [0.2.0] - 2026-11-09

### Added
- Tool annotations on every tool (`readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`), so
  clients can tell the read tools from the write tools and ask before a destructive call.
- Documentation: a tool reference generated from the tool schemas, an architecture guide, a guide to
  running Muninn, and contributing and security policies.
- A description for every tool parameter, including `project`, `page` and `output_format`.
- A test that fails when the tool reference and the code disagree.
- A guide to using the server: writing notes that search well, finding, reading and changing them.
- `mem_write` and `mem_edit` list the observations already saved that say nearly what the write added.
- `MUNINN_DEMOTE_CATEGORIES`: observation categories (such as `superseded`) that rank after current facts.
- One log line per tool call: the tool, the outcome, the time and the size of the answer.

### Changed
- `project` is optional in every tool, since the server holds one project.
- `mem_context` returns every related note by default; `since` still limits them.

### Fixed
- Writing a large note failed with *disk I/O error* (after the file was saved) when the container's root was read-only: SQLite now keeps temporary data in memory.
- A search for tags alone (`tag:coffee`) found nothing; it now lists the notes with those tags.

## [0.1.0] - 2026-11-05

### Added
- Twelve `mem_*` tools over a folder of Markdown notes: search, read, write,
  edit, move, delete, list, find, context, project, schema and the manual.
- An SQLite index with FTS5 (accent-insensitive) over notes, observations and passages.
- Embeddings from any OpenAI-compatible `/v1/embeddings` server, cached by passage text, so an edit
  re-embeds only what changed and a rename re-embeds nothing.
- Hybrid search by reciprocal rank fusion. Its text side matches inside one passage, and falls back
  to meaning alone when no passage holds every term.
- A periodic scan that indexes edits made outside the server.
- Read-only mode, which hides the write tools.
- `muninn-mcp index`, to build the index on one machine and copy it to another.
- A 7 MB static image on `scratch` that runs as an unprivileged user.

### Security
- Paths from clients cannot leave the notes folder through `..`, hidden segments or symlinks.
- Atomic writes, each with its own temporary file.

[0.3.0]: https://github.com/vitoramaral10/muninn-mcp/compare/v0.2.2...v0.3.0
[0.2.2]: https://github.com/vitoramaral10/muninn-mcp/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/vitoramaral10/muninn-mcp/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/vitoramaral10/muninn-mcp/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/vitoramaral10/muninn-mcp/releases/tag/v0.1.0
