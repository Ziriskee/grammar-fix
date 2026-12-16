# Project Rules

This is a JavaScript/TypeScript, Rust with react project.

## Project Structure

<!-- TODO: Describe your project structure here -->
<!-- Example:
- `src/` - Application source code
- `tests/` - Test files
- `docs/` - Documentation
-->

## Code Standards

### JavaScript/TypeScript

- Use TypeScript with strict mode where possible
- Prefer ESM imports over CommonJS require
- Use async/await over raw Promises

### Rust

- Use Result<T, E> for error handling
- Prefer ownership and borrowing over cloning
- Write documentation comments with ///

## Commands

### JavaScript/TypeScript

- **Build:** `npm run build`
- **Test:** `npm test`
- **Lint:** `npm run lint`

### Rust

- **Build:** `cargo build`
- **Test:** `cargo test`
- **Lint:** `cargo clippy`

## Package Manager

This project uses **npm**. Always use `npm` for installing dependencies.

## Custom Agents

The following custom subagents are available (invoke with `@agent-name`):

- **@backend-developer**: Server-side logic, APIs, and data processing
- **@frontend-developer**: UI implementation, components, and browser APIs
- **@fullstack-developer**: End-to-end feature development across the stack
- **@websocket-engineer**: Real-time communication and WebSocket protocol design
- **@typescript-pro**: TypeScript type system, generics, and advanced patterns
- **@javascript-pro**: Modern JavaScript, ES modules, and runtime optimization
- **@rust-engineer**: Rust ownership, lifetimes, and zero-cost abstractions
- **@react-specialist**: React hooks, state management, and component design
- **@vue-expert**: Vue 3 composition API, reactivity, and ecosystem
- **@angular-architect**: Angular modules, RxJS, and enterprise-scale SPAs
- **@nextjs-developer**: Next.js App Router, SSR, RSC, and deployment
- **@devops-engineer**: CI/CD pipelines, infrastructure, and deployment
- **@code-reviewer**: Code review with security and performance focus
- **@performance-engineer**: Performance profiling and optimization guidance
- **@build-engineer**: Build system configuration, caching, and optimization
- **@cli-developer**: CLI tool design, argument parsing, and UX patterns
- **@dependency-manager**: Dependency updates, audit, and compatibility checks
- **@git-workflow-manager**: Git workflow, branching strategy, and commit hygiene
- **@test-writer**: Test generation following project patterns
- **@embedded-systems**: Firmware, RTOS, and hardware interface programming
- **@mobile-developer**: Native and cross-platform mobile app development
- **@docs-writer**: Technical documentation and API reference writing
- **@refactorer**: Code refactoring with test verification
- **@mobile-app-developer**: Mobile UI/UX, app lifecycle, and platform guidelines

## Available Skills

The following skills are installed and will be loaded on demand:

- **git-release**: Release notes and version bumps
- **test-patterns**: Test generation following project conventions
- **dependency-audit**: Audit dependencies for vulnerabilities and license issues
- **changelog-generate**: Changelog generation from commit history
- **ci-pipeline**: CI pipeline configuration and optimization

## Conventions

- Use conventional commits: `feat:`, `fix:`, `chore:`, `docs:`, `refactor:`, `test:`
- Write meaningful commit messages that explain the "why"
- Keep PRs focused on a single concern
