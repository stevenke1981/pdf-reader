---
name: prd
description: Generate a Product Requirements Document for a feature or project before implementation. Use when asked to create a PRD, write requirements, plan a feature, spec a feature, or prepare work for the Ralph autonomous workflow.
license: MIT
compatibility: opencode
metadata:
  source: https://github.com/snarktank/ralph
  adapted-for: opencode
---

# PRD Generator

Adapted from `snarktank/ralph` for OpenCode project-local skills.

## Purpose

Create a clear Product Requirements Document before implementation. Do not start coding while using this skill unless the user explicitly asks to continue after the PRD is complete.

## Workflow

1. Receive the feature description.
2. Ask 3-5 essential clarifying questions only where the prompt is ambiguous.
3. Generate a structured PRD.
4. Save it to `tasks/prd-[feature-name].md` using kebab-case.

## Clarifying Questions

Prefer multiple-choice questions with lettered options so the user can reply quickly, for example:

```markdown
1. What is the primary goal?
   A. Improve onboarding
   B. Reduce support load
   C. Add a paid feature
   D. Other: [please specify]
```

Ask about:

- Problem and goal
- Target user
- Core functionality
- Scope boundaries
- Success criteria

## PRD Structure

Use this structure:

```markdown
# PRD: [Feature Name]

## Introduction
[Brief feature description and problem statement.]

## Goals
- [Specific outcome]

## User Stories

### US-001: [Small story title]
**Description:** As a [user], I want [feature] so that [benefit].

**Acceptance Criteria:**
- [ ] [Specific verifiable criterion]
- [ ] Typecheck passes
- [ ] Tests pass [when relevant]
- [ ] Verify in browser using browser/devtools skill [for UI stories]

## Functional Requirements
- FR-1: The system must...

## Non-Goals
- [Explicitly out of scope]

## Design Considerations
[Optional UI/UX notes, existing components, mockups.]

## Technical Considerations
[Optional dependencies, integration points, constraints.]

## Success Metrics
- [How success is measured]

## Open Questions
- [Remaining decisions]
```

## Story Rules

- Each story must be small enough for one focused implementation session.
- Acceptance criteria must be concrete and verifiable.
- Avoid vague criteria like "works well" or "good UX".
- Put dependency stories first, such as schema before backend, backend before UI.
- UI stories must include browser verification criteria.

## Output Rules

- Create `tasks/` if it does not exist.
- Save one PRD per feature as `tasks/prd-[feature-name].md`.
- If an existing PRD for the same feature exists, update it rather than creating duplicates unless the user asks for a new version.

## MIT License Notice

This skill adapts instructions from `snarktank/ralph`.

MIT License. Copyright (c) 2026 snarktank.

Permission is granted to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the software, subject to inclusion of the copyright and permission notice in substantial copies.
