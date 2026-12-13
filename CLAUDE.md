# CLAUDE.md — phaedrus

Read `AGENTS.md` first: it is the primary instruction file for this repo.
Do not assume another instruction file was auto-loaded. If anything here
conflicts with `AGENTS.md`, surface the conflict instead of silently
weakening the repo's rules.

## Claude Code notes

- Skills discovery: `.claude/skills/` is the Claude Code skills slot for
  this repo, where skills are present.
- Project memory, where present, lives under `.agents/memory/`.
- Keep the write boundaries in `AGENTS.md`: submissions go to the scan
  inbox only, the curated store is not written by submissions, and the
  lupin seam drafts payloads without ever writing lupin's files.
- Verification: use the routes named in `AGENTS.md` — the Cargo test
  suite on the host, or `nix flake check` for the sandboxed build.
