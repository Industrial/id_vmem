# id_vmem

Agent memory recalled on demand. Claude Code loads a project's `MEMORY.md` whole
at every session start; `vmem` keeps the markdown memory files as the source of
truth and answers with the few memories that bear on a question instead.

The format is Claude Code's own: one fact per file, frontmatter with `name`,
`description` and `metadata.type`, `[[name]]` links in the body, and one
`- [Title](file.md) — description` line per memory in `MEMORY.md`. Optional
`valid_from` and `superseded_by` fields (top level or under `metadata`) date a
fact and retire it in favour of a newer one.

## Use

```sh
vmem recall muninn deploy          # BM25 over name, description and body; best first
vmem recall -k 3 --all build pin   # superseded memories too
vmem remember --name small-commits --description "one change per commit" \
  --type feedback < body.md        # the file plus its MEMORY.md line; a taken name is refused
vmem lint                          # dangling links, duplicates, superseded chains, unlisted files
vmem hook user-prompt-submit       # Claude Code UserPromptSubmit hook (JSON in, JSON out)
vmem mcp                           # MCP server on stdio: recall, remember, lint
vmem dir                           # the memory directory in use
```

A recall answers, per hit, `name [type]: description` and the body lines that
matched, with their line numbers in the file; then up to three memories the hits
link to, one line each. The hook sends only strong hits (BM25 score at least
`--min`, default 5, and 60% of the best), one matched line each, and prints
nothing for a prompt that matches nothing.

The directory is `--dir`, else `VMEM_DIR`, else
`$CLAUDE_CONFIG_DIR/projects/<cwd as a slug>/memory` (`~/.claude` by default),
the same place Claude Code keeps it. For the hook, the session's `cwd` from the
payload picks it.

With Nix: `nix run github:Industrial/id_vmem`. With cargo: `cargo install id_vmem`.

## Development

```sh
devenv shell -- check       # fmt, clippy -D warnings, tests, cargo package
devenv shell -- check-nix   # alejandra, nix flake check
devenv shell -- coverage    # cargo llvm-cov, then id_vcov check against coverage.toml
devenv test                 # check and check-nix: the CI gate
```

Tests never touch a real memory directory: the program runs on in-memory
capabilities, and the binary's tests use the synthetic `tests/fixtures/memory`.

## License

MIT
