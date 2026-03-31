---
description: Search and manage the user's context database (recall-core) for documents, code, and memories.
---

# recall-core context database

The user has a local context database managed by `rcl`. Use it to find relevant context and store learnings.

## Searching for context

When the user asks about their codebase, docs, repos, or prior context:

```bash
# Quick relevance check (short summaries)
rcl search "query" --level l0

# More detail for planning
rcl search "query" --level l1

# Full content when you need it
rcl search "query" --level l2

# Machine-readable output
rcl search "query" --level l0 --json
```

## Browsing stored context

```bash
# List all documents
rcl ls

# List documents under a prefix
rcl ls resources/

# JSON output for structured processing
rcl ls --json
```

## Storing memories

When you learn something important about the user's preferences, project decisions, or patterns:

```bash
rcl remember "key" "value"
rcl remember "preferred-test-framework" "vitest over jest" --source "session-123"
```

## Recalling memories

```bash
rcl memories
rcl memories --json
```

## When to use this

- Before starting a task, search for relevant context: `rcl search "topic" --level l0`
- When you discover a user preference or project decision, store it: `rcl remember`
- When the user references past work or context, check: `rcl search` and `rcl memories`
