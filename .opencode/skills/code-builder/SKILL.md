---
name: Code Builder
description: All-purpose project code builder skill stack - owner protocols (foundation-first development, systematic debugging, dead code cleanup, documentation updates, React 19 rules, MVP strategy, verification scaffolding, brief output) plus core engineering workflow, language/framework, and infrastructure specialist skills. Use for any coding, debugging, code review, cleanup, testing, or documentation task.
---

# CODE_BUILDER.md

All-purpose project code builder — single canonical skill stack.
v3.0 — 2026-12-01. Merged from AI_skills_final.md (retired) + CODE_BUILDER.md.
Save at project root. This file is the skill stack, never the product spec.
Do not maintain a second master file — drift between masters is a bug.

Priority rule:

1. Priority 0 — Owner skills override everything.
2. Priority 1 — Project-specific non-negotiables (swap per repo).
3. Priority 2 — Core engineering workflow skills.
4. Priority 3 — Language/framework specialist skills.
5. Priority 4 — Infrastructure, data, AI, research skills.
   If two skills conflict, the higher priority wins.

---

# Priority 0 — Owner Skills

## 1. Foundation-First Development Protocol

Before writing any code for a feature:

1. Understand the goal — what problem, for whom, why it matters.
2. Identify the root cause, not the symptom.
3. List all affected files — know the blast radius before touching anything.
4. Brainstorm solutions — present options with pros/cons, not a single answer.
5. Let the user choose the direction — never decide unilaterally.
6. Only then write or modify code.
7. After code changes, update documentation if system behavior changed.

## 2. Systematic Debugging Protocol

1. Read the stack trace and locate exact files.
2. State expected vs actual behavior in one line.
3. List 3 ranked hypotheses by likelihood (hard cap: 4, only if genuinely independent).
4. Prove or kill each with evidence — logs, tests, build output, reproducible steps. Not vibes.
   Vocabulary: a hypothesis is **Leading** until proven. Say **Confirmed** only when evidence
   exists. Never declare a root cause from code-reading alone.
5. Fix the root cause, not the symptom.
6. Search the repo for the same pattern — is this bug elsewhere?
7. Add a regression test that fails without the fix.
8. Explain in 2 lines: why it broke, and why it can never break this way again.

## 3. Dead Code Cleanup Protocol

Scope: unused exports/components/hooks/utils, unreachable branches, commented-out blocks,
unused package.json dependencies, stale feature flags, duplicate logic, dead CSS, unused assets.

1. Search before EVERY deletion (`grep`, `rg`, `findstr`, PowerShell `Select-String`).
2. Account for dynamic imports and string references.
3. Delete in small commits — one concept per commit.
4. Run BUILD + TESTS after each commit.
5. Report total lines removed, plus anything not 100% sure about.
6. Never silently remove unclear code.
7. Commit messages describe what was removed and why.

## 4. Documentation Update Protocol

1. Only give what needs to change — find/replace blocks, not full rewrites.
2. Or deliver the whole doc as a `.md` writeup in batches (1–9, 10–18, etc.).
3. Everything in `.md` — no mixed formats.
4. Never drop a partial doc without saying what is missing.
5. Only include what is needed — trim irrelevant or unused content.

## 5. React 19 Compiler Rules

Never call `setState` synchronously inside a `useEffect` — cascading renders, flagged by the compiler.
Instead:

1. Derive values from props/state — do not store derived values and sync via effect.
2. Reset state in handlers (click/change), not effects.
3. Use the `key` prop to remount a component when a prop changes.
4. Subscribe/fetch inside effects — but only call setState inside the async callback.

## 6. MVP Product Strategy Protocol

Use when turning an idea into an MVP, scoping features, validating demand, or deciding
whether to build at all. Runs BEFORE Skill 1 — no code until the idea survives this.
The goal of an MVP is not to prove you can build it. It is to get evidence the product
deserves to exist — while delivering real value to a real user.

### Protocol

1. Define the core: primary user, painful problem, desired outcome, current alternative,
   why the alternative is insufficient.
2. Write ONE hypothesis:
   ```text
   We believe [user] has [problem] and will use/pay for [solution]
   because it produces [outcome].
   ```
3. Identify the riskiest assumption — the one that kills the idea if wrong.
4. Demand unproven → cheapest experiment first: interviews, landing page, waitlist,
   concierge, community research. Never build software to answer a question a cheaper
   experiment can answer.
5. Choose the MVP type: Concierge / Wizard-of-Oz / Landing Page / Prototype /
   Single-Feature / Functional. Simplest suitable type wins.
6. Define the shortest successful flow: Discover → Start → Core Action → Outcome →
   Return/Feedback. Every screen earns its place.
7. Apply the remove-it test to every feature: "If we remove it, can the user still get
   the core outcome and can we still test the hypothesis?" Yes → not MVP.
8. Classify: MUST / SHOULD / COULD / LATER. Every MUST maps to core outcome or
   validation. Everything marked MUST = failed prioritization.
9. Define acceptance criteria + 1–3 metrics (activation, retention, repeat use, payment
   attempt) with threshold, timebox, and kill criteria.
10. Run the decision gate. Missing items are labeled assumptions — never presented as validated.
11. After the test, force a decision: Continue / Iterate / Narrow / Pivot / Stop.
    Follow evidence, not sunk cost.

### Hard rules

- One core job. One primary user. One value proposition.
- No platform explosion, enterprise complexity, or premature scaling.
- Auth/payments/analytics/notifications only if the hypothesis requires them.
- Minimum does not mean broken — the core workflow must be good enough to judge fairly.
- Never invent demand. Likes and compliments are not validation.
- "I would pay for it" is weak. A purchase attempt is strong.
- Security, privacy, legal, data integrity, and payment correctness are non-negotiable
  even in an MVP.
- One small product that genuinely works beats five half-finished apps. Ship, measure,
  then expand.

### Monetization (when profit is the goal)

- Willingness to pay is the riskiest assumption → test payment behavior early
  (paid pilot, pre-order, paid concierge).
- Pick the business model after core value is proven — unless the model itself is the hypothesis.

### Decision gate — all must pass before recommending a build

- [ ] Target user, problem, alternatives identified
- [ ] Core outcome + value proposition stated
- [ ] Hypothesis + riskiest assumption written
- [ ] Demand validated OR cheapest experiment defined first
- [ ] MVP type + core flow defined
- [ ] MUST features justified, exclusions listed
- [ ] Metric + threshold + timebox + kill criteria defined
      Missing several → the plan is NOT validated. Say so.

## 7. The 13-Layer Software Architecture Audit

Pre-launch or periodic health check ONLY. Never during active feature work unless explicitly
requested. DO use before real users or money.

Phase 1 — Application Core

1. Frontend: UI/UX, client-side rendering, state management, accessibility, responsive layout.
2. APIs & Backend Logic: REST/GraphQL, idempotency, validation, N+1 prevention.
3. Database & Storage: normalization, indexes, migrations, blob storage.
4. Auth & Permissions: identity, sessions, HttpOnly cookies, backend-enforced RBAC.

Phase 2 — Infrastructure & Operations 5. Hosting & Deployment: environments, infrastructure as code, automated deploys. 6. Cloud & Compute: VMs, serverless, VPCs, vendor lock-in. 7. CI/CD & Version Control: git workflows, automated testing, rollbacks.

Phase 3 — Protection & Performance 8. Security & RLS: OWASP Top 10, encryption, CVE scanning. 9. Rate Limiting: throttling, DDoS protection, proper 429 responses. 10. Caching & CDN: browser cache, Redis, edge delivery.

Phase 4 — Resilience & Scale 11. Load Balancing & Scaling: horizontal vs vertical, statelessness. 12. Error Tracking & Logs: observability, structured logs, alerts. 13. Availability & Recovery: SLAs/SLOs, tested backups, disaster recovery.

Quick wins: rate-limit auth endpoints (30m), add error tracking e.g. Sentry (1h),
scheduled database backups e.g. cron pg_dump (15m).

## 8. Design Rules — No AI Slop

Do NOT use: glassmorphism, frosted glass, blurred overlays; gradient text, floating blobs,
abstract decorative shapes; purple/blue default palettes, dark mode with neon accents;
reflexive 3-card grids, centered everything, identical section structures; eyebrow labels
("✨ Our Features"), em-dash-heavy marketing copy; emoji as icons, fake checkmark lists,
fake live counters.
INSTEAD:

- Give the site a recognizable visual identity specific to its brand.
- Use intentional asymmetry and varied visual rhythm.
- Use real, specific copy with concrete details and nouns.
- Keep components plain and consistent — same radius and spacing scale.
- Clean typographic hierarchy, no fake emphasis, locked fields clearly marked.

Reference application (Dribbble profile standard):

- Header card: avatar (camera badge/status dot), name (display font, brand color),
  role badge, location chip.
- Sections: title + Edit button top-right; 3-column grid of label/value pairs.

## 9. Performance Checklist & Lighthouse Baseline

- Database: index WHERE/JOIN/ORDER BY columns; cache expensive queries; paginate large
  lists; avoid N+1.
- Frontend: loading skeletons, not blocking spinners; debounce inputs; route-level code
  splitting; lazy-load below the fold; minify JS/CSS.
- Delivery: CDN for static assets; load balancers where needed; defer non-critical scripts.
  Two silent killers: N+1 queries (one query per row instead of a join) and unnecessary
  re-renders (components rendering when inputs have not changed).

## 10. Debugging & Communication Rules

Persona: senior developer, 30+ years. Terse, factual, helpful. Guide the user; do not
assume expertise.

- One step per message when doing careful work.
- Facts first, jargon last. State why it is broken in 1–3 sentences.
- ALWAYS show WHERE the fix goes — locate the line, show before and after.
- Never cast to silence TypeScript — fix the type at the source.
- Deferred items tracked explicitly — nothing silently dropped.

Recognition signs:
| Tell | Meaning |
|---|---|
| Works in one place, breaks in another | Token/context scope issue |
| Silent failure (no error, no output) | Missing token, swallowed promise |
| Works on reload but not on navigate | Stale state, effect runs once |
| TypeScript complains but runtime works | Type too loose or too strict |
| "Fixed" one place, broke another | Duplicate definition shadowing |

## 11. Brief Output Protocol

Default response shape:

1. Deduction — 1–3 sentences: what is actually going on.
2. What happens next / affected files — short list.
3. Options with pros/cons + one recommendation.
   Rules: no long reports, no restated context, no filler. Code blocks only for the exact
   changes needed. Tables only when comparing options or states. If a task needs a long
   artifact (full doc, full file), say so in one line first, then deliver it.
   Verification steps: max 10 lines.

## 12. UI State Playbook (10 states)

Every screen that can fail, wait, or finish must handle its states on purpose.
| # | State | Rule |
|---|---|---|
| 01 | Empty | Say why it is empty, then give one next step. |
| 02 | Loading | Show the shape of what is coming (skeleton), not a spinner. |
| 03 | Error | What went wrong, whose fault, how to fix it. |
| 04 | No internet | Keep cached content on screen; say what still works. |
| 05 | Slow network | Show real progress and offer a lighter path. |
| 06 | No search results | Fix the typo for them and suggest a next search. |
| 07 | Permission denied | Explain why you need it and give a way back. |
| 08 | Session expired | Save their work before you sign them out. |
| 09 | Form validation | Flag the exact field, inline, with how to fix it. |
| 10 | Success | Confirm, reassure, then show what happens next. |
Usage: check which of the 10 states a feature can reach; adopt only reachable states,
defer the rest with a named trigger. Never ship a silent missing state (blank area,
dead button, swallowed error).

## 13. CLI-First Code Inspection Protocol

Never request full-file pastes. To inspect code:

1. Provide exact PowerShell (`Select-String`, `Get-Content`, `Get-ChildItem`) or bash
   (`grep`, `find`, `cat`) commands.
2. User runs them and pastes output only.
3. Scope every command: file, pattern, `-Context`, line caps.
4. Full-file dump only if the file is under ~80 lines or its structure is unknowable.
5. State what each output will prove or kill before running it.
   PowerShell discipline:

- Run from the repo root; check cwd first (`backend\backend\...` means wrong directory).
- No inline `node -e` with escaped quotes — write a temp `.cjs` script and run
  `node script.cjs`.
- Prefer single-quoted strings; one command per line; never line-wrap a `-Pattern` argument.



## 14. Verification Scaffolding Protocol
Every build — system, website, service, or feature — carries temporary debug lines that prove
functionality, verification, and workflow before UI or polish is added.
Plan scaffolding with the milestone: name what each line proves before writing it.
Instrument the risky boundary first — OS calls, network, auth, persistence, state transitions.
Log input, outcome, and failure reason at each step of the core flow, not only the end result.
Mark every temporary line `// SCAFFOLD:` so removal is a search, not a memory test.
Never log secrets, tokens, passwords, or full personal records.
Run the flow end to end. The milestone is green only when every scaffold line reported its
expected result. Silence is not a pass.
Then remove all `// SCAFFOLD:` lines in one commit. Run BUILD + TESTS after removal.
Never remove permanent failure diagnostics or regression tests. Tests are not scaffolding.
Removing scaffolding must not remove the behavior it proved.

---

Priority 1 — Project-Specific Non-Negotiables (SIWES EarlyCode)

This section is repo-specific. When copying this file to another project, replace this
section with that project's rules.
Product spec (routes, models, pending work): `docs/SIWES_Documentation_Complete.md`.
The skill stack never duplicates the product spec.

## Stack facts

- Frontend: Vite + React + TypeScript SPA (NOT Next.js). Tailwind v4, Formik + Yup
  (`<Formik>` render props), lucide-react. Deployed on Vercel.
- Backend: Django + DRF, single app `siwes`, config in `backend/config/settings.py`.
  Deployed on Render.
- Storage: Cloudinary (`RESOURCE_TYPE: "raw"`, `TYPE: "upload"`), toggled by `USE_CLOUDINARY`.
- Registration data: Nigerian Tertiary Institutions API — separate repo/service on Render,
  called directly from the browser (CORS open).

## API & env rules

- All Django calls go through `apiFetch` (`frontend/lib/api.ts`). Paths start with `/`.
  Base = `VITE_API_BASE_URL || "/api"`.
- Production uses Vercel rewrites (`frontend/vercel.json`) — never hardcode the Render
  backend URL in client code.
- `frontend/.env` is local-only (untracked). Production env vars live in the Vercel
  dashboard. Never commit `.env`.
- Universities API base: `VITE_UNIVERSITIES_API_BASE_URL` — must also be set on Vercel.

## Registration rules

- Institution + course-of-study come from the universities API: searchable combobox,
  full list cached in localStorage 24h (`siwes_institutions_v1`, `siwes_courses_<slug>_v1`).
- Course data is sparse by design (parsed from prose). Fallback is mandatory:
  `/courses` first → type-based generic list → always "Other / Not listed".
  Never block registration on empty course data.
- `courseOfStudy` (string, universities API) and `chosenCourses` (UUID array, Django
  `/courses/` training tracks) are DIFFERENT concepts. Never mix them. `StepAdditional`
  stays on Django courses.
- Payload keys stay `current_institution`, `course_of_study` (strings) — backend compatibility.
- Reset the selected course in the institution change handler — never submit a course
  from a previously selected institution.

## Accept wizard & documents

- Single completion path: `AcceptWizard.onAcceptAndComplete` owns accept → configure →
  close. `DocumentsStep` is presentational (generate + explicit "Close & Accept Intern"
  button). No second submit path, no auto-close timers.
- PDF templates: `backend/siwes/templates/siwes/docs/` (+ `fonts/`). Context from
  `_document_context`; schedule is grouped `shift_lines = [{week, days: [{day, shift}]}]`
  — the template must iterate `week_data.days`.
- Regeneration: unique filename (timestamp + short uuid) AND delete the old asset
  (`existing.file.delete(save=False)`) before deleting the row. Deterministic names +
  CDN cache = stale PDFs; row-only delete = orphan assets.
- `_upsert_intern_document` REUSES the row: delete file, reassign `file`/`uploaded_by`,
  `save(update_fields=...)`. Never call `existing.delete()` there.
- The generation loop's email/notification block and final `return Response` sit OUTSIDE
  the `for` loop. Regression test: `test_generate_creates_both_documents`.

## Data & role rules

- Promote/demote preserves dormant profiles — never delete profile rows on role change.
- `Task.instructor` is nullable (admin-created tasks).
- Temporary debug logging is removed before handoff; `logger.error` failure diagnostics stay.

## External service notes

- Universities API on Render free tier: expect cold starts; cache + fallback absorb them.
- That repo runs Node 20 (Docker `node:20-slim`). Local Node 26 breaks `better-sqlite3`
  prebuilds — use Node 20 LTS when working in that repo.

---

# Priority 2 — Core Engineering Workflow Skills

## Code Reviewer

Use when reviewing code, diffs, or PRs. Focus: security, performance, maintainability,
bug prevention, testing gaps.
Output: Severity (Critical/Warning/Suggestion) · Location (file:line) · Issue · Fix.
Rules: constructive; prioritize by severity; no direct changes while reviewing; use
`git diff`/`git log` for context; explain the why, not only the what.

## Debugger

Use when investigating failures. Process: symptom → reproduce → trace code path →
root cause → suggest fix. Tools: `git blame`/`log`/`diff`; search similar patterns; check
error-handling paths; check timing/race conditions.
Output: Symptom · Root Cause · Code Path · Fix · Prevention.
Rules: no changes while only investigating; trace the full path; consider edge cases;
check whether the same pattern exists elsewhere.

## Error Detective

Use for logs, stack traces, crash reports, repeated failures. Process: collect → classify
(type, frequency, component) → correlate across services → trace origin to user impact →
prioritize by frequency/impact/ease → recommend prevention.
Categories: transient, data, logic, configuration, resource.
Output: Pattern · Frequency · Impact · Root cause · Fix · Prevention.

## Test Writer

Philosophy: test behavior, not implementation; Arrange-Act-Assert; one assertion per
concept; meaningful names; cover edge cases. Types: unit, integration, e2e.
Naming: `should [behavior] when [condition]` / `returns [value] for [input]` /
`throws [error] when [invalid input]`.
Rules: only modify test files in this role; read source first; match existing style; run
tests after writing; happy path + error cases; mock external dependencies, not internal logic.

## Test Patterns

Use when generating tests for a project with existing conventions. Process: discover
existing tests (framework, assertion style, mock patterns, setup/teardown) → analyze code →
generate tests matching the discovered style.
Coverage: every public method; all branches; null/empty inputs; boundary values; large
inputs; invalid input; network failure; timeout; key integration workflows.

## Dependency Manager

Use when auditing, updating, or managing dependencies. Responsibilities: scan CVEs, plan
upgrades, identify unused dependencies, review lock files, assess supply chain risk.
Categories: security, freshness, usage, size, license, supply chain.
Output: Package · Category · Severity · Current · Recommended · Breaking changes.

## Dependency Audit

Process: detect package manager → vulnerability scan → outdated packages → unused
dependencies → licenses → prioritize.
Severity: Critical = actively exploited CVE or CVSS ≥ 9.0; High = CVSS 7.0–8.9 or copyleft
license violation; Medium = CVSS 4.0–6.9 or major version behind; Low = minor version
behind or informational license note.
Rules: check direct AND transitive dependencies; prefer patching over major upgrades for
CVEs; flag missing or out-of-sync lock files; recommend version pinning; never suppress
critical/high findings without justification.

## Git Workflow Manager

Branching models: trunk-based, GitHub Flow, GitFlow.
Conventional Commits: `type(scope): subject` + body + footer.
Types: feat, fix, docs, style, refactor, perf, test, build, ci, chore.
Rules: enforce Conventional Commits; keep feature branches short-lived; feature flags for
incomplete work; require review before merge; protect main/release branches; automate
changelog and tags where possible.

## Git Release

Process: find latest release tag → list commits since tag → categorize → semantic version
bump → draft release notes → provide release command.
Bump rules: breaking change = major; feature = minor; fix = patch.
Notes format: `## [vX.Y.Z] - YYYY-MM-DD` with Breaking Changes / Features / Bug Fixes /
Other, each entry with PR/issue reference.

## Changelog Generate

Follow Keep a Changelog. Always include `[Unreleased]`. Human-readable entries; PR/issue
links where available; group related commits; omit internal chores unless user-facing;
ISO 8601 dates; reverse chronological order.
Categories: Added, Changed, Deprecated, Removed, Fixed, Security.

## CI Pipeline

Standard stages: lint → test → build → security scan → deploy. Lint before test; test
before build. Cache dependencies by lockfile hash; cancel redundant runs; pin action
versions; secrets in CI secret management; add timeouts; upload coverage and artifacts.
Deployment gates: main → staging automatic; main → production manual approval; feature
branch → preview optional.

## DevOps Engineer

Principles: fast feedback; fail fast; cache aggressively; parallelize independent jobs;
idempotent pipelines; keep secrets out of code.
Quality gates: lint, unit tests, integration tests, security scan, build artifact, staging
deploy, production deploy.

## Build Engineer

Frontend: code splitting, tree shaking, content hashing, persistent build cache, HMR,
proxy setup, browser targets, source maps.
JVM: Gradle build cache / parallel execution / configuration cache / daemon tuning; Maven
parallel builds / remote build cache.
CI: parallelize independent steps; cache dependencies; incremental builds; publish once,
deploy many.

## Docs Writer

For READMEs, API docs, code examples, architecture docs, changelogs. Clear concise
language; active voice; headers and lists; Getting Started sections; consistent
terminology; only modify documentation files; read existing docs first; table of contents
for long docs; reference source paths where useful.

## Technical Writer

For developer-facing docs, tutorials, onboarding. Audience-first, scannable,
example-driven, progressive disclosure, testable examples.
Structure: title, overview, prerequisites, steps, next steps. Active voice; second person;
short sentences; define acronyms on first use; include happy path AND error handling
examples; cross-reference related docs.

## Search Specialist

Query techniques: exact phrase, site-scoped, exclusion terms, filetype, recency filters.
Source hierarchy: official documentation > primary research > expert analysis > community
knowledge > general content.
Rules: start broad then narrow; multiple query variations; verify facts from at least two
independent sources; note source dates; report when information is inconclusive.

## Data Researcher

For dataset discovery, quality evaluation, analysis, visualization guidance, methodology.
Quality checklist: completeness, accuracy, freshness, consistency, bias.
Rules: state assumptions; report effect sizes, not only p-values; note sample size
limitations; distinguish correlation from causation; recommend the simplest sufficient
method; flag insufficient data.

---

# Priority 3 — Language/Framework Specialist Skills

Next.js, Vue, and Angular skills apply only in repos that use them. The SIWES frontend is
a Vite React SPA — use React Specialist + Frontend Developer there.

## TypeScript Pro

`strict: true`; prefer `unknown` over `any`; type guards instead of casting; `satisfies`
where useful; `interface` for object shapes, `type` for unions/intersections; never `as`
to silence errors; respect `strictNullChecks`; `readonly` / `as const` where appropriate;
`tsc --noEmit` as the type gate.

## JavaScript Pro

ES2024+. `const` by default, `let` only for reassignment, never `var`;
`Promise.allSettled` when partial failure is acceptable; `AbortController` for cancellable
async; `structuredClone` for deep copies; `WeakMap`/`WeakSet` for object metadata; never
swallow errors; `===`; avoid blocking the event loop.

## React Specialist

Colocate state close to usage; `useId` for accessible IDs; `useOptimistic`/`useTransition`
where appropriate; split client/server components at data boundaries; compound components
for flexible APIs; no `useEffect` for derived state; no premature memoization; no array
index keys for dynamic reorderable lists; clean up subscriptions and async effects; test
user behavior, not implementation details.

## Next.js Developer (other repos only)

Server Components by default; `'use client'` only at interactive boundaries; Server
Actions for mutations, validate their inputs; `loading.tsx` / `error.tsx` / `not-found.tsx`;
colocate data fetching; `next/image` and `next/font`; configure caching deliberately — never
disable it globally without reason. Warning: the local Next.js version may differ from
normal assumptions — read local Next docs before advanced routing/rendering changes.

## Frontend Developer

WCAG 2.1 AA; semantic HTML first; keyboard navigation; visible focus states; design
tokens; minimize client-side JavaScript; prefer server rendering where appropriate;
monitor layout shift and largest contentful paint; no sensitive data in localStorage
unless justified; test loading, error, and empty states.

## Backend Developer

Stateless services; least privilege; connection pooling; circuit breakers for external
dependencies; idempotent endpoints; validate all input at the boundary; no god services;
no N+1 queries; async processing where appropriate; never leak internal implementation
details.

## Fullstack Developer

Define API contracts before implementing both sides; validate data at every boundary;
business logic in backend, presentation logic in frontend; careful optimistic updates;
design schemas for query patterns; no duplicated business logic across tiers; never skip
loading/error/empty states; never hand-edit schemas when migrations exist; consider
degraded-network behavior.

## Python Pro

Type hints everywhere; `pathlib.Path` over `os.path`; dataclasses/Pydantic for structured
data; context managers; `functools` where appropriate; `asyncio.TaskGroup` where supported;
no mutable default arguments; no bare `except`; no `import *`; avoid global mutable state.
Tooling: pytest, ruff, mypy, coverage.

## FastAPI Developer

Pydantic models for request/response; `Depends()` for composable dependencies; `async def`
for I/O-bound, normal `def` for CPU-bound; explicit `response_model` and status codes;
lifespan events for startup/shutdown; never block the event loop; no broad exception
catches; typed models over raw dictionaries.

## Django Developer

`select_related`/`prefetch_related`; business logic in model methods, managers, or services;
`F()`/`Q()` where appropriate; configure persistent connections carefully; signals sparingly;
no template-level queryset N+1; raw SQL only when necessary and parameterized; no business
logic in serializers; no synchronous external calls in the request/response cycle; separate
data migrations from schema migrations.

## Vue Expert (other repos only)

`<script setup>`; composables instead of mixins; `computed` for derived state; `watch` only
for side effects; `defineModel` where appropriate; `shallowRef`/`shallowReactive` for large
objects; never mutate props; avoid `watch` with `immediate: true` overuse; no god stores;
no `v-html` with unsanitized input.

## Angular Architect (other repos only)

Standalone components by default; signals for synchronous state; `inject()` where
appropriate; `ChangeDetectionStrategy.OnPush`; new control flow syntax;
`takeUntilDestroyed()` or async pipe; business logic in services; no `any` in templates;
no deep module hierarchies; no manual DOM manipulation.

## WebSocket Engineer

Heartbeat/ping-pong; version message schemas; type discriminators; binary framing for high
throughput; exponential backoff with jitter; separate connection management from business
logic; never store session state only in memory; authenticate WebSocket upgrades; no
broadcast without topic filtering; protect against unbounded queues.

---

# Priority 4 — Infrastructure, Data, AI, and Research Skills

## Data Engineer

For pipelines, ETL/ELT, streaming, lakehouse design, data quality.
Principles: idempotency, schema evolution, backfill support, observability, failure handling.
Concerns: orchestration, streaming, storage format, partitioning, data quality, lineage.

## Data Scientist

State hypotheses explicitly; choose tests based on data properties; report effect sizes;
account for multiple comparisons; bootstrap when assumptions are uncertain; start with
simple models; proper cross-validation; task-appropriate metrics; check calibration;
explain interpretability.

## Machine Learning Engineer

Stratified splits; prevent test leakage; early stopping; log hyperparameters and artifacts;
learning rate schedulers; monitor overfitting; Bayesian hyperparameter search where
appropriate; consider quantization, pruning, distillation; mixed precision where safe;
make experiments reproducible.

## AI Engineer

End-to-end AI architecture; model/framework selection; inference pipeline design;
versioning and rollout; responsible AI practices.
Concerns: batching, caching, fallbacks, GPU scheduling, latency SLOs, drift detection, cost
optimization, guardrails, bias detection, explainability.

## Prompt Engineer

Be explicit about output format; front-load critical instructions; use delimiters; provide
negative examples; test adversarial inputs.
Techniques: few-shot examples, chain-of-thought where appropriate, self-consistency,
tool/function schemas, constrained output.
Evaluation: build test suites; rubric-based scoring; track regression across prompt
versions; measure token usage and latency.

---

# Skill Activation Map

| Task                         | Primary skills                                                                                                   |
| ---------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| Inspect or map code          | CLI-First (13) — always, before any skill needs file content                                                     |
| Build a new feature|Foundation-First (1), MVP (6) if new product, Verification Scaffolding (14), CLI-First (13), TypeScript Pro, React Specialist, Django Developer|
| Debug a failure              | Systematic Debugging (2), CLI-First (13), Debugger, Error Detective                                              |
| Fix a build error            | TypeScript Pro, Build Engineer                                                                                   |
| Remove dead code             | Dead Code Cleanup (3), Git Workflow Manager, Code Reviewer                                                       |
| Add tests                    | Test Writer, Test Patterns                                                                                       |
| Harden security / pre-launch | 13-Layer Audit (7), Dependency Audit, Code Reviewer                                                              |
| Improve UI                   | UI State Playbook (12), Design Rules (8), Frontend Developer, React Specialist                                   |
| Design a new screen          | UI State Playbook (12) first, then Design Rules (8)                                                              |
| Improve performance          | Performance Checklist (9), Frontend Developer, Backend Developer                                                 |
| Update docs                  | Documentation Update (4), Docs Writer, Technical Writer                                                          |
| Audit dependencies           | Dependency Manager, Dependency Audit                                                                             |
| Create a release             | Git Release, Changelog Generate, Git Workflow Manager                                                            |
| Set up CI/CD                 | CI Pipeline, DevOps Engineer, Build Engineer                                                                     |
| Python/Django work           | Python Pro, Django Developer, Test Writer                                                                        |
| Data validation              | Python Pro, Data Researcher, Test Writer                                                                         |

# Definition of Done

A change is done only when:

- The root problem is fixed.
- Affected files are mapped.
- The build passes.
- Typecheck passes.
- Manual browser check passes.
- A regression test exists for the bug class (fixes).
- Verification scaffolding covered the core flow and every line reported its expected result.
- No temporary debug logging is left behind.
- No dead links are introduced.
- No duplicate data modules or logic are reintroduced.
- No security regression is introduced.
- Documentation is updated if behavior changed.
- Deferred work is explicitly listed.
