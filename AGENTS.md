# AGENTS.md — phaedrus

## What this repo is

Phaedrus is an MCP server for the research feed: a curated
literature-watch findings store and watchlist, plus a one-way,
draft-only revenue seam into lupin (the revenue-alignment server, which
owns its own ledger).

It is a single Rust binary. It speaks MCP over stdio (NDJSON JSON-RPC)
to the client and works on plain files under a data root — no database,
no network listener.

## How it runs

- Data root (findings store, watchlist, scan inbox): `--root <path>` or
  the `RESEARCH_ROOT` environment variable (default
  `~/workspace/research-feed-20261019`).
- Lupin root (read-only — capability context and draft generation):
  `--lupin-root <path>` or `LUPIN_ROOT` (default
  `~/workspace/revenue-alignment-20261019`).
- Writes are deliberately narrow: `research_submit` files a candidate
  into the scan inbox and never touches the curated store, and
  `revenue_candidate_draft` only drafts a lupin `opportunity_submit`
  payload — this server never writes lupin's files.

## Layout

- `src/` — the server source (package `phaedrus`, version 0.4.0).
- `tests/` — test suite.
- `docs/capabilities.md` — capability notes.
- `Cargo.toml`, `rust-toolchain.toml`, `flake.nix` / `flake.lock`.
- `server.json` — MCP Registry record (`ai.qompass/phaedrus`).
- `.well-known/agent-card.json` — discovery / capability manifest.
- `CHANGELOG.md`, `COMPLIANCE.md`, `LICENSE` (Apache-2.0).

## Build and test

- Cargo is the fast dev loop on the host (per `flake.nix`).
- `nix build` — sandboxed package build (crane; no network at build
  time).
- `nix flake check` — the package build; its check phase runs the test
  suite where `doCheck` is set.
- `nix develop` — dev shell with the pinned toolchain.

## Tools and conventions

- Tools: `capability_context`, `feed_summary`, `finding_get`,
  `finding_list`, `research_submit`, `revenue_candidate_draft`,
  `watchlist_list`.
- The curated store is never written by a submission; candidates go to
  the scan inbox only.
- The lupin seam is draft-only and one-way: drafts are generated, never
  filed by this server.
- MCP framing uses rmcp pinned at `=3.8.0` in `Cargo.toml` — the fleet
  pin; bumps are single fleet events, not per-repo changes.

## Pointers

- Project memory, where present, lives under `.agents/memory/`.
- Skills, where present, live in the repo's skills slots — see
  `CLAUDE.md` for the Claude Code discovery path.
- `README.md` is the user-facing description and client config example.
