# ADR-0001: Record architecture decisions

- Status: Accepted
- Date: 2026-12-29
- Release: v0.1.0

## Context

Tusi is a long-term mathematical library with many planned stages. Design
decisions must stay traceable so that later work can understand why a
choice was made and what alternatives were rejected.

## Decision

Record every significant architectural decision as a numbered Architecture
Decision Record (ADR) in `docs/adr/`. Each record states the context, the
decision, the consequences, and the alternatives that were considered.
Module-level design specifications go in `docs/design/`.

## Consequences

- Later stages can review earlier reasoning.
- A change to an accepted decision needs a new ADR that supersedes the old
  one. Old records are never edited to hide history.
- The records are plain Markdown and need no special tool to read.
