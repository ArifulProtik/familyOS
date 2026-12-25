# cupcake

**cupcake** is a full-stack **Laravel for Rust** web application with an **Inertia v3 + Svelte 5 + TypeScript + Tailwind CSS v4** frontend, **PostgreSQL**, and **Bun**.

## Product Vision & Phase 1 Scope

The first major phase centers on a social chat experience built around expressive identity and an **Apple-inspired custom design system**:

1. **Design System & Visual Language** — Custom tokens, typography, surfaces, translucency, elevation, spacing, motion, and reusable Svelte 5 primitives (planned in `DESIGN.md` and `resources/js/components/ui/`).
2. **Auth, Profile & Onboarding** — Session authentication, unique `@handle`, display name, bio, cover picture upload, and onboarding flow.
3. **3D Avatar Studio & Hover Animations** — Onboarding lets users build a customizable 3D avatar (Reddit-style and richer). Users pick an avatar animation that plays on hover.
4. **WeChat-Style Contacts & QR Discovery** — Personal QR code generation and scanning, contact requests, contact list, avatars, and cover pictures.
5. **Real-Time Chat** — Messaging experience built on top of contacts, animated avatars, and cover pics (1:1 chat first).

Keep changes scoped to the active sub-project and agree on specs before implementing major subsystems.

## Stack & Tooling

- **Backend:** Laravel Rust `0.5` (Rust edition 2024, Tokio/Axum)
- **Database:** PostgreSQL 16+ (local app DB: `cupcake_app`; CI test DB: `cupcake_test`)
- **Frontend:** Inertia v3 + Svelte 5 (runes, strict TypeScript) + Tailwind CSS v4 + Vite Plus
- **Package Manager & Scripts:** Bun (`bun.lock`)
- **Quality:** `rustfmt`, `clippy`, `eslint` (`eslint-plugin-svelte`), `prettier` (`prettier-plugin-svelte`, `prettier-plugin-tailwindcss`), `svelte-check`
- **Git Hooks:** `lefthook` (parallel `pre-commit` checks on staged files)
- **Repository:** `git@github.com:ArifulProtik/cupcake.git` (`main`)

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models, factories, and policies.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — Forward-only database migrations.
- `resources/js/app.ts` — Inertia v3 + Svelte 5 client entry point (`@inertiajs/vite` auto-resolves pages).
- `resources/js/pages/` — Inertia Svelte 5 page components (`inertia::render("Foo/Bar", ...)` → `Foo/Bar.svelte`).
- `resources/views/app.html` — Root HTML template.
- `resources/css/app.css` — Tailwind CSS v4 entry point and design tokens.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).
- `docs/superpowers/specs/` — Design specifications.

## Commands

- Dev environment: `bun run dev` (Rust server, queue worker, and Vite dev server)
- App commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>`
- Rust tests: `cargo test` (filter by name, e.g. `cargo test welcome`)
- Rust lint: `cargo clippy --all-targets -- -D warnings` (or `bun run rust:clippy`)
- Rust format: `cargo fmt` / `cargo fmt -- --check` (or `bun run rust:fmt` / `bun run rust:fmt:check`)
- Frontend typecheck: `bun run check` (`svelte-check`)
- Frontend lint: `bun run lint` / `bun run lint:fix`
- Frontend format: `bun run format` / `bun run format:check`
- Frontend build: `bun run build` (or `bun run build:ssr` for SSR)

## Conventions

- **Check installed framework docs first.** Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- **Follow existing patterns.** Check sibling files before adding new code. Organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- **Lean, resource-oriented handlers.** Use standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- **Idiomatic Rust.** Favor clear domain names, short cohesive functions, and shallow structure over speculative layers of indirection. Use comments sparingly—only for a non-obvious _why_.
- **Svelte 5 & Inertia v3.** Always use runes (`$props`, `$state`, `$derived`, `$effect`), explicit TypeScript prop types matching Rust `props!`, Inertia `<Link>` for internal navigation, and Inertia form helpers (`<Form>` / `useForm`) rather than raw `<form>` submissions.
- **Tailwind CSS v4.** Configure tokens in `resources/css/app.css` via `@import 'tailwindcss'` and `@theme` (do not create `tailwind.config.js`). Match `cupcake`'s design language once `DESIGN.md` is initialized.
- **Testing.** Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly. Do not test framework behavior itself.
- **Secrets & Databases.** Never commit `.env` files, API keys, or database credentials; keep placeholders only in `.env.example`. Always target `cupcake_app` (or `cupcake_test` in CI) and do not touch unrelated local databases (such as the pre-existing `cupcake` DB).

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `ai-sdk` — AI agents, tools, structured output, streaming chat, conversations, embeddings, media generation, classification, and AI fakes.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Server-side Inertia v3 integration patterns (note: this repo uses **Svelte 5 + Bun**, not React/npm as described in the upstream starter skill).
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
