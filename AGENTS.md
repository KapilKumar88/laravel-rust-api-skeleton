# Laravel for Rust Application

This is a JSON API built with Laravel for Rust, for any front end to consume. It has no views or frontend assets.
What it must do is in `docs/SPEC.md`.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`api.rs`, `tasks.rs`, `password.rs`, `docs.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware.
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/jobs/` — Queued jobs.
- `database/migrations/` — Database migrations.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`

The toolchain also lives in the Docker app container: prefix commands with `docker compose exec app`. If an edit seems to have no effect there, run `cargo clean -p app` (the container clock drifts, so Cargo can test a stale build).

## Security rules

These are strict. Every change satisfies each rule that applies to it. If one can't be satisfied, ask the user before writing the code. When you finish, say which rules the change touched and which test covers each.

**Access and secrets**

- Scope every query for user-owned records by the signed-in user. Another user's record answers 404.
- Take request bodies through `Valid<T>` with a declared authorization. Writes use `fills = Model`, and the handler sets server-owned columns such as `user_id`.
- Secret model fields carry `#[serde(skip)]`. Store tokens as hashes, and keep plain tokens and passwords out of the database, queued payloads and logs: mail that carries a token is sent directly, not queued.
- Bind parameters in raw SQL, read environment variables through `src/config/`, and commit no secrets.

**Abuse limits**

- Every route is rate limited, public ones included. An authenticated group adds `throttle_failed_auth` before `Authenticate`, then its `Throttle`.
- Disk space a user can fill (file count and bytes) has a ceiling set in `src/config/`, checked while holding a row lock.

**Uploads and files**

- Check both the extension and the file's contents. A new file type needs its signature in `matches_extension`.
- Derive the stored MIME type and file name on the server. Store on the private disk and link with `download`.

**Consistency**

- Writes that must succeed together share one `db::transaction`.
- Remove files written by a rolled-back write. Delete a record's files from a queued job, so failures retry.
- A `unique` rule is backed by a unique index, and `db::is_unique_violation` becomes the same validation error.

**Exposure and supply chain**

- Public responses reveal no versions, internals or account existence (registration's "email taken" is the spec's one exception).
- Ship no example or starter routes, channels, events or commands.
- Pin third-party scripts to an exact version with `integrity`, and downloads in builds to a checksum. The app container drops all capabilities and sets `no-new-privileges`, and containers publish ports on `127.0.0.1` only.
- After changing dependencies, `cargo audit` is clean. The project has no CI, so run it, the tests and Clippy yourself.

**Data lifecycle**

- A table that grows with traffic has a scheduled prune in `src/console/mod.rs`.
- Every foreign key has an index.

**Proof**

- Every protection has a test that fails when the protection is removed. Run it both ways before calling it done.

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Before writing code in one of these areas, load its skill under `.agents/skills/`:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
