# cupcake Initial Setup Design

**Date:** 2026-12-25
**Repository:** `https://github.com/ArifulProtik/cupcake.git`
**Default Branch:** `main`

## Goal

Bootstrap the `cupcake` repository from an empty directory with:

1. Git and GitHub repository connection (`origin` pointing to `ArifulProtik/cupcake.git`).
2. A **Laravel Rust** backend wired to **Inertia + Svelte 5** (runes, TypeScript, Tailwind CSS) with a minimal welcome page.
3. Local **PostgreSQL** database (`cupcake_app`) configured via gitignored `.env` (safe placeholders only in `.env.example`).
4. **Bun** (upgraded to latest) as the JavaScript package manager and script runner.
5. Linting, formatting, and typechecking for both Rust and frontend code.
6. **Lefthook** pre-commit hooks for fast staged-file verification.
7. GitHub repository hygiene: PR template, issue templates, CI workflow, `CODEOWNERS`, Dependabot, `.editorconfig`, `.gitignore`, `README.md`, and `CONTRIBUTING.md`.

## Architecture & Stack

### Backend (Laravel Rust)

- Scaffolded with the official Laravel CLI (`laravel new --rust`).
- PostgreSQL database driver feature enabled in `Cargo.toml` matching the scaffolded framework version.
- Local database name: `cupcake_app` (created on locally installed PostgreSQL; credentials stored strictly in gitignored `.env`, never committed).
- `.env.example` contains placeholder values only (`DATABASE_URL=postgres://username:password@localhost:5432/cupcake_app`).

### Frontend (Inertia + Svelte 5)

- Managed with **Bun** (upgraded via `bun upgrade`).
- Svelte 5 (`mount()` + runes) integrated with `@inertiajs/svelte`, TypeScript (strict), and Tailwind CSS via Vite.
- Minimal `Welcome.svelte` page rendered by the root Inertia route as a clean starting point.

### Code Quality & Tooling

- **Rust:**
    - `rustfmt.toml` with repository formatting defaults.
    - `cargo clippy --all-targets -- -D warnings`.
- **Frontend:**
    - ESLint flat config (`eslint.config.*`) with TypeScript and `eslint-plugin-svelte` (Svelte 5 support).
    - Prettier with `prettier-plugin-svelte` and `prettier-plugin-tailwindcss` (plus `.prettierignore`).
    - `svelte-check` for Svelte/TypeScript diagnostics.
- **Scripts (via `bun run`):**
    - `dev`, `build`, `lint`, `lint:fix`, `format`, `format:check`, `check`
    - `rust:check`, `rust:fmt`, `rust:fmt:check`, `rust:clippy`, `rust:test`

### Git Hooks (`lefthook`)

- Installed as a local dev dependency (`lefthook`) with `prepare` script running `lefthook install`.
- `lefthook.yml` `pre-commit` (parallel):
    - `rustfmt`: `cargo fmt -- --check` (glob: `*.rs`)
    - `clippy`: `cargo clippy --all-targets -- -D warnings` (glob: `{*.rs,Cargo.toml,Cargo.lock}`)
    - `eslint`: `bunx eslint {staged_files}` (glob: `*.{js,ts,svelte,mjs,cjs}`)
    - `prettier`: `bunx prettier --check {staged_files}` (glob: `*.{js,ts,svelte,css,html,json,md,yml,yaml}`)
    - `svelte-check`: `bun run check` (glob: `*.{svelte,ts}`)

### GitHub Hygiene & CI

- `.github/PULL_REQUEST_TEMPLATE.md` — Summary, Type of Change, Related Issues, Verification Checklist, Screenshots/Notes.
- `.github/ISSUE_TEMPLATE/` — `bug_report.yml`, `feature_request.yml`, `config.yml`.
- `.github/workflows/ci.yml` — Runs on PRs and pushes to `main`:
    - Rust job: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
    - Frontend job: `bun install --frozen-lockfile`, `bun run format:check`, `bun run lint`, `bun run check`, `bun run build`.
- `.github/dependabot.yml` — Weekly updates for `cargo`, `npm` (or `bun` compatible), and `github-actions`.
- `.github/CODEOWNERS` — `* @ArifulProtik`.
- Root files: `.editorconfig`, `.gitignore`, `README.md`, `CONTRIBUTING.md`.

## Security Constraints

- Never commit `.env` or database credentials anywhere in the repo, spec, commits, or templates.
- Verify `git status` and staged diff explicitly exclude `.env` before committing/pushing.

## Verification Criteria

- `bun --version` reflects the upgraded version.
- Local Postgres database `cupcake_app` exists and connects cleanly using `.env`.
- Initial migrations (if provided by the scaffold) succeed against `cupcake_app`.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` pass.
- `bun run format:check`, `bun run lint`, `bun run check`, `bun run build` pass.
- `lefthook` hooks are installed and run cleanly on commit.
- Remote `origin` is connected and `main` is pushed cleanly to `https://github.com/ArifulProtik/cupcake.git`.
