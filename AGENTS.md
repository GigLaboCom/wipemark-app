# Wipemark — notes for coding agents

Native Rust + GPUI desktop tool that strips AI provenance marks from the
user's own content. `README.md` says what it does; `CONTRIBUTING.md` has
the build, the gates and the rules a change keeps.

The working notes are in the developer repository, the private
`GigLaboCom/wipemark-dev`, which `scripts/dev-checkout.sh` clones into
`dev/` (in a worktree: links it to the main copy's `dev/`). When `dev/` is
there, read `dev/working-notes.md` first: it is the short version of every
rule, the gates and where things are, and `CLAUDE.md` imports it. Without
`dev/`, a `dev/…` path in a comment names a document you cannot open.

Three rules hold either way:

* **A commit has human authors only** — no `Co-Authored-By:` naming an
  LLM, no `Claude-Session:` line, no "Generated with" line, here and in
  anything sent upstream.
* **Nothing private enters this repository**: no developer document, no
  path into a developer's machine, no machine's or employer's name, no
  private infrastructure, no secret. `scripts/install-hooks.sh` turns on
  the pre-commit scan (gitleaks), with the private rules when `dev/` is
  there.
* **A routine choice follows the industry's standard default.** When a
  decision is ordinary — a default value, a name, a timeout, a protocol
  or process detail, a UI convention — and neither these rules nor the
  working notes settle it, take the established standard: the vendor's
  documented default, the platform's convention, what the widely used
  tools do. Say which standard in the commit or the decision record; do
  not invent a variant and do not stop to ask the owner (the owner,
  2026-12-04).

Keep this file and `CLAUDE.md` saying the same rules.
