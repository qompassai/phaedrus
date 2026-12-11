# Capability doc — phaedrus

- **Server:** phaedrus 0.4.0 (`ai.qompass/phaedrus`)
- **Implementation:** rmcp
- **Protocol era:** 2026-07-28
- **Transport:** stdio
- **Surface of record:**
  - The installed server at `/opt/phaedrus/bin/phaedrus` (gunsmith specs generated from source commit `3fb4088`; the installed binary is the Apps build — see the divergence note in §2)
  - This repo's source on `main`, plus the Apps branch `pax/phaedrus-apps-20261209` (tip `ef11974`) where the installed build's extra surface lives
- **Evidence rule:** every claim below traces to a live probe of the installed server (2026-12-11) or to source in this tree — file and line named where it matters.
- **Scope:** this doc is descriptive and prescriptive only; it changes no code.

---

## Format spec — the fixed section set for every fleet capability doc

- Every fleet MCP server carries one capability doc in its repo's docs, following this exact section set, in this order:
  - **0. Header**
    - Server name, version, registry name, implementation, protocol era, transport
    - The surface of record (installed binary / card / specs) and the date of the probe the doc rests on
    - Example:
    ```markdown
    # Capability doc — phaedrus

    - **Server:** phaedrus 0.4.0 (`ai.qompass/phaedrus`)
    - **Implementation:** rmcp
    - **Protocol era:** 2026-07-28
    - **Transport:** stdio
    - **Surface of record:** the installed server at `/opt/phaedrus/bin/phaedrus` (probe date 2026-12-11)
    ```
  - **1. Instructions**
    - The server's `instructions` string, drafted to the surveyed pattern (see the fleet instructions survey)
    - First line ≤ 250 chars carrying the key rule (some clients show only the first 250 chars of a deferred server's first line)
    - Call rules paired with skip rules
    - Failure behaviour stated
    - Total ≤ 2,048 chars (the known client truncation ceiling)
    - The doc prints the string verbatim and its two counts
    - Example (excerpt — the string as entered, first and last lines shown):
    ```json
    "instructions": "Check phaedrus before answering anything about the estate's literature watch — what research has been found, watched, or filed: feed_summary first for the shape of the feed, then finding_list and finding_get for the findings themselves.\n…\nFinding ids and query ids are exactly as finding_list and research_submit return them. If an id does not resolve, list or file again; never approximate an id."
    ```
  - **2. Capability declarations**
    - Field by field, alphabetical (completions, experimental, extensions, logging, prompts, resources, tools)
    - Current declaration (from a live discover/probe or the code)
    - Recommended declaration
    - The behaviour that backs it — or why it stays undeclared
    - No recommended declaration without the behaviour that backs it
    - Example (one field, entered as phaedrus enters it):
    ```json
    "resources": {}
    ```
    - Example (the field's doc entry):
    ```markdown
    - **Current:** declared `{}`
    - **Recommended:** keep `{}`
    - **Why:** `list_resources` returns four resources and `read_resource` serves each from live state; no `subscribe` (no update notifications exist) and no `listChanged` (the list is static per build).
    ```
  - **3. Per-tool annotations**
    - A table over *every* tool from a live `tools/list`
    - The four hints (readOnly, destructive, idempotent, openWorld)
    - Current value (or "unset → spec default") and recommended value
    - Each justified by what the tool does in code
    - The meaning of each hint, with its spec citation
    - Example (one tool's row, and the profile it should carry):
    ```markdown
    | finding_list | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Lists curated findings from the store loaded from disk; writes nothing. |
    ```
    ```json
    "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
    ```
  - **4. Completions candidates**
    - Which prompt arguments / resource-template variables should complete, and from which server-held set
    - If no surface exists where completions apply, the doc says so plainly, with the evidence
    - Example (the exchange a candidate would serve):
    ```json
    → { "method": "completion/complete",
        "params": {
          "ref": { "type": "ref/prompt", "name": "recall" },
          "argument": { "name": "note", "value": "dec" } } }

    ← { "result": { "completion": {
          "values": ["decisions.md", "december-walk.md"],
          "total": 2, "hasMore": false } } }
    ```
    - Example (the no-surface verdict, as phaedrus's doc states it):
    ```markdown
    - **Verdict: none.** Live probes return `-32601 method not found` for both `prompts/list` and `resources/templates/list`, and all four resources are fixed URIs with no template variables — there is no argument surface a `completion/complete` handler could serve.
    ```
  - **5. Structured-output candidates**
    - Which tools should declare `outputSchema` and return `structuredContent` (schema shape sketched for the top candidates)
    - Which stay text, and why
    - Example (one candidate's declaration):
    ```json
    "outputSchema": { "type": "object", "properties": { "findings_by_system": { "type": "object", "additionalProperties": { "type": "integer" } }, "findings_by_kind": { "type": "object", "additionalProperties": { "type": "integer" } }, "systems_watched": { "type": "array", "items": { "type": "string" } }, "watch_entries": { "type": "integer" }, "parse_errors": { "type": "integer" } }, "required": ["findings_by_system", "findings_by_kind", "systems_watched", "watch_entries", "parse_errors"] }
    ```
  - **6. Gaps summary**
    - The delta between current and recommended, ordered by value
    - The implementation backlog this doc creates
    - Example (one gap entry):
    ```markdown
    - **1. No tool carries annotations.**
      - Every tool in the live `tools/list` omits `annotations`, so the spec defaults describe all eight — and the defaults are wrong for seven of them.
      - Fix: set the §3 profiles in `tool_definitions`. No behaviour change.
    ```

---

## 1. Instructions

- **Current state: none.**
  - A live `server/discover` against the installed server returns `supportedVersions`, `capabilities`, and `_meta` server info — no `instructions`.
  - In source, `get_info` (`src/server.rs`, `impl ServerHandler for PhaedrusServer`) states it outright: "The baseline reported no instructions; none are set."
- **Counts:** 1,671 chars total; first line 236 chars.
- **Cite:** [MCP schema — `instructions` on the discover/initialize result](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter:**

```json
"instructions": "Check phaedrus before answering anything about the estate's literature watch — what research has been found, watched, or filed: feed_summary first for the shape of the feed, then finding_list and finding_get for the findings themselves.\nPhaedrus is the research-feed server. It holds the curated findings store and the watchlist (per-system venues and search terms), files new candidates into a scan inbox for human curation, and drafts revenue candidates for lupin. It never curates, and it never writes lupin's files.\nUse watchlist_list for what is watched, capability_context for lupin's capability vocabulary, and revenue_candidate_draft for a draft lupin opportunity_submit payload for one finding — the draft is not a submission; lupin validates and files it.\nFile new material only through research_submit: a candidate (finding, roadmap, test) or a query. A submission never enters the curated store. A query returns a QRY-<SYSTEM>-<NNN> id; check its curated answer with query_status by that id or by the ref you filed with it — pending is the normal state until a human curates an answer.\nIf the question is not about the research feed, the watchlist, or a revenue draft, do not call phaedrus at all; general questions about prior work and decisions belong to bloch.\nRead every error by name — finding not found, query not found, ref already in use by another query — and stop: an error means the item is not curated or the filing was refused. Never invent a finding id, a query id, or a curated answer.\nFinding ids and query ids are exactly as finding_list and research_submit return them. If an id does not resolve, list or file again; never approximate an id."
```

- **Drafting notes** — each forced by the live surface:
  - The string names eight tools, not seven: the live `tools/list` includes `capability_context` (the card census caught the same omission — commit `99d0b1f`).
  - The query path is the non-obvious workflow the field exists to carry: `research_submit` with `kind: "query"` mints the `QRY-<SYSTEM>-<NNN>` id (`submit_query` in `src/server.rs`), and only a human curator's `**Answers:**` / `**Ref:**` record makes `query_status` report `answered` — so the string teaches callers that `pending` is normal, not a failure to retry against.
  - Failure behaviour is the server's own taxonomy: domain failures return `isError` content carrying `{"error": msg}` (verified live: `finding not found`, `id or ref is required`); the string names the load-bearing ones.

## 2. Capability declarations

- **Source:** the live `server/discover` result (installed server, 2026-12-11).
- **Current declarations, as returned:**

```json
"capabilities": {
  "extensions": { "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] } },
  "resources": {},
  "tools": {}
}
```

- **Divergence note (read before the fields):**
  - The installed binary is the **Apps build**: its `extensions` declaration, its fourth resource (the board), and `finding_list`'s `_meta.ui` link are backed by `src/app.rs`, which exists only on branch `pax/phaedrus-apps-20261209` (commits `8f0b33f`, tip `ef11974` — the gunsmith card regeneration at that tip names it "the installed Apps build").
  - On `main` (tip `a099ec4`), `get_info` enables only tools and resources, `resource_definitions()` returns three resources, and there is no `src/app.rs`.
  - A rebuild from `main` would silently lose the extension and the board. That is gap 4 in §6; the entries below describe the installed server, with the backing branch named per field.

### completions

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - No surface exists for completions to attach to: live `prompts/list` and `resources/templates/list` both return `-32601 method not found` (see §4).
  - Declaring it would promise a handler with nothing to complete.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (only if a surface existed — phaedrus enters nothing):

```json
"completions": {}
```

### experimental

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server offers no experimental, non-standard capability.
  - Everything it does is in the era's core surface or the one declared extension.
- **Cite:** [MCP schema — `experimental` capability map](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter** (phaedrus enters nothing):

```json
"experimental": {}
```

### extensions

- **Current:** `io.modelcontextprotocol/ui` with `mimeTypes: ["text/html;profile=mcp-app"]`
- **Recommended:** keep, unchanged
- **Why:**
  - Backed in the installed build: `src/app.rs` (Apps branch) serves the research-feed board as the `ui://phaedrus/research-feed` resource, rendered at read time from `finding_list` / `feed_summary` / `watchlist_list` data; the resource carries `_meta.ui` with an empty-domain CSP and no permissions (verified live in `resources/list` and `resources/read`).
  - `finding_list`'s tool definition carries the `_meta.ui.resourceUri` link to the board (verified live in `tools/list`).
  - Caveat: the backing code is **not on `main`** — see the divergence note above and gap 4 in §6.
- **Cite:** [MCP — Extensions overview](https://modelcontextprotocol.io/extensions/overview)
- **What you enter:**

```json
"extensions": { "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] } }
```

### logging

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server emits no `notifications/message`; startup and argument warnings go to stderr (`src/main.rs`).
  - Logging is also deprecated in the 2026-07-28 era.
  - Nothing to declare.
- **Cite:** [MCP — Logging](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/logging)
- **What you enter** (phaedrus enters nothing):

```json
"logging": {}
```

### prompts

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server defines no prompts and implements no prompts handler: live `prompts/list` returns `-32601 method not found`, not an empty list.
  - Its guidance to callers belongs in `instructions` (§1), not in prompt templates it does not have.
- **Cite:** [MCP — Prompts](https://modelcontextprotocol.io/specification/2026-07-28/server/prompts)
- **What you enter** (phaedrus enters nothing):

```json
"prompts": { "listChanged": false }
```

### resources

- **Current:** declared `{}`
- **Recommended:** keep `{}`
- **Why:**
  - Backed by two handlers in `src/server.rs` (`impl ServerHandler for PhaedrusServer`):
    - `list_resources` returns `resource_definitions()` — on `main`, three resources, all `text/markdown`: `research://findings` ("Curated findings"), `research://watchlist` ("Watchlist"), `research://design` ("Feed design"). The installed Apps build chains a fourth, `ui://phaedrus/research-feed` (`app::board_resource()`), `text/html;profile=mcp-app` — four total, verified live.
    - `read_resource` dispatches on the URI: the board URI is rendered live by `app::render_board`; each `research://` URI maps to a file under the data root — `research://findings` → `FINDINGS.md`, `research://watchlist` → `WATCHLIST.md`, `research://design` → `DESIGN.md` — and the file's text is returned as `text/markdown`. A missing file reads as empty (verified live: all three returned empty text against an unpopulated root), never as an error.
    - Any other URI is the surface's one protocol error: `-32602` invalid params, `unknown resource uri` (verified live; `read_resource` in `src/server.rs`).
  - No `subscribe` — the server sends no resource-update notifications; a read always reloads from disk, so subscribers would gain nothing.
  - No `listChanged` — the resource list is fixed per build; both flags correctly absent, so plain `{}` is the accurate declaration.
- **Cite:** [MCP — Resources](https://modelcontextprotocol.io/specification/2026-07-28/server/resources)
- **What you enter:**

```json
"resources": {}
```

### tools

- **Current:** declared `{}`
- **Recommended:** keep `{}`
- **Why:**
  - Backed: 8 tools served from compiled-in definitions (`tool_definitions()` in `src/server.rs`); the live `tools/list` matches the source catalog name-for-name.
  - No `listChanged` — the tool list cannot change within a build, so the flag's absence is accurate.
- **Cite:** [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter:**

```json
"tools": {}
```

- **Net:**
  - The declared set is honest for the installed build.
  - The capability-class gaps sit beside this object: the missing `instructions` (§1), the missing annotations (§3), and the fact that the extensions/resources backing is not on `main` (gap 4).

## 3. Per-tool annotations

- **Source:** live `tools/list` against the installed server — **8 tools**, and **not one carries `annotations`**.
- **In source:** `tool_definitions()` (`src/server.rs`) builds each tool with `Tool::new(name, description, map)` and sets no annotations; the one post-construction tweak in the installed build adds `finding_list`'s `_meta.ui` link, nothing else.
- **Consequence:** the spec defaults describe every tool — readOnly **false**, destructive **true**, idempotent **false**, openWorld **true** — and those defaults are wrong for seven of the eight tools (all seven reads and the draft tool are presented as destructive, open-world writes).
- **Cite:** [MCP — Tools (annotations)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter — the read profile** (seven tools: every tool except `research_submit`):

```json
"annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
```

- **What you enter — the write profile** (`research_submit` only):

```json
"annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false }
```

- **What each hint means** (spec wording, [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)):
  - **`readOnlyHint`** — if true, the tool does not modify its environment.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`destructiveHint`** — if true, the tool may perform destructive updates to its environment; if false, the tool performs only additive updates.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`idempotentHint`** — if true, calling the tool repeatedly with the same arguments will have no additional effect on its environment.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`openWorldHint`** — if true, the tool may interact with an "open world" of external entities; if false, the tool's domain of interaction is closed.
    - The schema's own example: the world of a web search tool is open, whereas that of a memory tool is not.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **Standing caveat (the schema's own note):** all annotation properties are *hints* — they are not guaranteed to faithfully describe tool behaviour, and clients should never make tool-use decisions based on annotations received from untrusted servers.
    - Cite: [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

- **Reading the table:** every cell shows current → recommended. Every current value is `unset → spec default`, because nothing is set.

| Tool | readOnly | destructive | idempotent | openWorld | Justification (from the handlers in `src/server.rs`) |
|---|---|---|---|---|---|
| capability_context | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Reads lupin's `CAPABILITIES.md` under the configured lupin root, parses `\| CAP-` rows, keyword-filters; the seam is read-only by design and writes nothing anywhere. |
| feed_summary | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Counts over the store loaded from disk (`summary()` in `src/store.rs`): findings by system/kind, systems watched, parse health. No side effects. |
| finding_get | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | One curated finding by id from the loaded store; a miss is an `isError` result (`finding not found`), not a mutation. |
| finding_list | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Lists curated findings, optionally filtered by system, from the loaded store. (Its `_meta.ui` board link is not an annotation concern.) |
| query_status | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Pure correlation read: matches a filed query id or caller ref against curator-written `**Answers:**` / `**Ref:**` linkage. It curates nothing and infers nothing (`query_status` in `src/server.rs`). |
| revenue_candidate_draft | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | The name suggests a write; the behaviour is a read. `revenue_draft()` (`src/store.rs`) formats a lupin `opportunity_submit` payload in memory from one finding — this server never writes lupin's files, and the draft is not persisted anywhere. |
| watchlist_list | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Lists watchlist entries (per-system venues and terms), optionally filtered by system. No side effects. |
| research_submit | unset → F → F | unset → T → **F** | unset → F → F | unset → T → **F** | The surface's only write: appends one candidate entry to the feed's own `scans/SCAN-INBOX.md` — additive only, never the curated store, so destructive F. Idempotent F is load-bearing: a repeat candidate filing appends a second entry, and a repeat query filing deduplicates only when the same ref, system, and normalized title all match (`submit_query`); otherwise it mints a fresh `QRY-` id. |

- **openWorld F is correct for all 8:** phaedrus interacts only with its own data root and the configured lupin root — a closed, configured domain, never an open set of external entities. That the store's *subject* is external literature does not make the tool's interaction open-world; it reads curated files, it does not search the web.
- **Argument-handling note (not an annotation concern, recorded for callers):** missing or non-string fields degrade to empty and unknown arguments are ignored (`src/server.rs` module header), so a malformed call surfaces as a named domain error (`system, title, source, and summary are all required`), not a protocol error.

## 4. Completions candidates

- **Verdict: none — plainly, with the evidence.**
- **Why:**
  - Completions attach to prompt arguments and resource-template variables.
  - Live probes of the installed server return `-32601 method not found` for both `prompts/list` and `resources/templates/list` — the handlers do not exist, so there are no prompts and no resource templates.
  - All four resources are fixed URIs (`research://findings`, `research://watchlist`, `research://design`, `ui://phaedrus/research-feed`) with no template variables.
  - There is no argument surface a `completion/complete` handler could serve, so the `completions` capability stays undeclared (§2).
- **The near-misses worth recording:**
  - `finding_get`'s and `revenue_candidate_draft`'s `id` arguments are chosen from a server-held set (finding ids returned by `finding_list`), and `query_status`'s `id` / `ref` from the filed-query set — all *look* like completions candidates.
  - But completions do not apply to tool arguments — only to prompt arguments and resource-template variables.
  - If phaedrus ever grows prompts (e.g. a "brief me on system X" prompt taking a system argument), that argument becomes the first real candidate, completing from the systems named in `feed_summary`'s `systems_watched`.
  - Until then: nothing to build.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (the exchange shape, for when a surface exists — phaedrus serves none today):

```json
→ { "method": "completion/complete",
    "params": {
      "ref": { "type": "ref/prompt", "name": "recall" },
      "argument": { "name": "note", "value": "dec" } } }

← { "result": { "completion": {
      "values": ["decisions.md", "december-walk.md"],
      "total": 2, "hasMore": false } } }
```

## 5. Structured-output candidates

- **The finding:**
  - **No tool returns `structuredContent`, and none declares an `outputSchema`.**
  - Verified live: `tools/call` probes of `feed_summary`, `finding_list`, `watchlist_list`, and `capability_context` return a single text content block and no `structuredContent` key.
- **In source:** the one result constructor, `text_result` (`src/server.rs`), serializes the payload value to a JSON *string* inside a text block — every payload is already machine-shaped JSON, carried as prose.
  - Failures go through `err_result`: `isError` results carrying `{"error": msg}` as text, with no structured content — by design, and correctly so.
- **Recommendation:** return `structuredContent` alongside the text and declare `outputSchema` — the payload discipline already exists; only the carriage and the declaration are missing.
- **Cite:** [MCP — Tools (`outputSchema` / `structuredContent`)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

- **Candidate 1 — feed_summary** (the fixed-shape health check every caller runs first)
  - Shape is exact: `summary()` in `src/store.rs` builds it, and the live probe returned precisely these five keys.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "findings_by_system": { "type": "object", "additionalProperties": { "type": "integer" } }, "findings_by_kind": { "type": "object", "additionalProperties": { "type": "integer" } }, "systems_watched": { "type": "array", "items": { "type": "string" } }, "watch_entries": { "type": "integer" }, "parse_errors": { "type": "integer" } }, "required": ["findings_by_system", "findings_by_kind", "systems_watched", "watch_entries", "parse_errors"] }
```

- **Candidate 2 — finding_list / finding_get** (the query surface)
  - Field sets from the handlers' payload construction in `src/server.rs`; `finding_get` adds `relevance`.
  - **What you enter (finding_list):**

```json
"outputSchema": { "type": "object", "properties": { "findings": { "type": "array", "items": { "type": "object", "properties": { "id": { "type": "string" }, "title": { "type": "string" }, "system": { "type": "string" }, "kind": { "type": "string" }, "source": { "type": "string" }, "status": { "type": "string" } } } }, "parse_errors": { "type": "integer" } }, "required": ["findings", "parse_errors"] }
```

- **Candidate 3 — query_status** (the state machine callers poll)
  - Shape from `query_status` in `src/server.rs`; `state` is a two-value enum and `answers` is the payoff field.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "id": { "type": ["string", "null"] }, "ref": { "type": ["string", "null"] }, "system": { "type": "string" }, "title": { "type": ["string", "null"] }, "state": { "enum": ["pending", "answered"] }, "answers": { "type": "array", "items": { "type": "string" } } }, "required": ["state", "answers"] }
```

- **Candidate 4 — research_submit** (the receipt is the caller's correlation handle)
  - Two success shapes exist and the schema must admit both: candidate filings return `{filed, note}`; query filings return `{filed, id, ref, note}`.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "filed": { "type": "string" }, "id": { "type": "string", "pattern": "^QRY-" }, "ref": { "type": ["string", "null"] }, "note": { "type": "string" } }, "required": ["filed", "note"] }
```

- **Candidate 5 — revenue_candidate_draft** (the draft *is* a payload for another server's tool)
  - Shape from `revenue_draft()` in `src/store.rs` — the most literally machine-shaped output on the surface, since its consumer is lupin's `opportunity_submit`.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "submit_via": { "type": "string" }, "arguments": { "type": "object", "properties": { "title": { "type": "string" }, "source": { "type": "string" }, "lane": { "type": "string" }, "why_it_fits": { "type": "string" } } }, "note": { "type": "string" } }, "required": ["submit_via", "arguments"] }
```

- **The remaining reads** (watchlist_list, capability_context):
  - Simple envelopes — `{watchlist: [{system, venue, terms}]}` and `{capabilities: [{id, name}]}` (both observed live) — follow the same pattern at lower urgency; declare once the shape is pinned.
- **What stays text: error results, deliberately.**
  - A refusal is a sentence with a name (`finding not found`, `query not found`, `ref already in use by another query`, `malformed ref: …`).
  - Forcing it into a schema would spend the schema budget where no client needs machine shape.
  - The `isError` flag already carries the machine-readable part.

## 6. Gaps summary — the backlog this doc creates, ordered by value

- **1. No tool carries annotations.**
  - Every tool in the live `tools/list` omits `annotations`, so the spec defaults describe all eight — readOnly false, destructive **true**, idempotent false, openWorld **true** — and the defaults are wrong for seven of them: every pure read, and the draft tool that writes nothing, presents to clients as a destructive, open-world write, indistinguishable from the one real write.
  - A client applying the spec's defaults-plus-hints logic cannot tell `feed_summary` from `research_submit`.
  - Fix: set the two profiles in §3 in `tool_definitions` (read profile ×7, write profile ×1). No behaviour change.
- **2. No `instructions`.**
  - Every client session currently meets phaedrus as a bare tool list, and the non-obvious rules — submit-never-curates, the query id/ref correlation path, `pending` as the normal state, draft-is-not-a-submission — are exactly what the field exists to carry.
  - Fix: set the §1 string in `get_info`. One string, no surface change.
- **3. `structuredContent` returned by 0 of 8 tools; `outputSchema` declared on 0 of 8.**
  - Every payload is already JSON — serialized into a text block by the single `text_result` constructor — so clients must parse prose to get data the server already holds as a value.
  - Fix: have `text_result` also set `structured_content`, and declare the §5 schemas, `feed_summary` and the finding surface first. Small, central change: one constructor serves all eight tools.
- **4. The installed build's Apps surface is not on `main`.**
  - The live `extensions` declaration, the `ui://phaedrus/research-feed` board resource, and `finding_list`'s `_meta.ui` link are backed by `src/app.rs`, which exists only on `pax/phaedrus-apps-20261209` (`8f0b33f`, tip `ef11974`).
  - A rebuild or reinstall from `main` silently drops all three while the registry card keeps advertising them.
  - Fix: land the Apps branch (an Owner act), or re-derive the board on `main`. Until then this doc's §2 entries for extensions and resources describe the installed build, not the `main` source.
- **5. Absent surfaces answer `-32601 method not found` instead of empty lists.**
  - `prompts/list` and `resources/templates/list` error at the protocol level because the handlers are unimplemented, where a client probing politely would read `[]` as "none".
  - The declarations stay honest either way (both capabilities are undeclared), so this is polish, not correctness.
  - Fix: implement the two list handlers returning empty lists, if a client is ever observed mishandling the error.
- **Everything else probed needs no work:**
  - The capability declarations themselves (for the installed build)
  - The resources handlers' behaviour, including the missing-file-reads-empty rule and the one protocol error for unknown URIs
  - The absence of completions and prompts
