# Contributing to cupcake

## Prerequisites

- **Rust** 1.99+ (`rustup`, `cargo`, `rustfmt`, `clippy`)
- **Bun** 1.5+
- **Node.js** 22+ (for Vite Plus tooling compatibility where required)
- **PostgreSQL** 16+
- **Laravel CLI** (`curl -fsSL https://laravel.com/install.sh | sh`)

## Local Setup

1. Copy `.env.example` to `.env` and update `DATABASE_URL` with your local PostgreSQL credentials.
2. Generate an app key if empty: `laravel key:generate` (or `cargo run -- key:generate`).
3. Create your local database (e.g. `createdb cupcake_app`).
4. Install frontend dependencies and git hooks:
    ```sh
    bun install
    bunx lefthook install
    ```
5. Run migrations:
    ```sh
    laravel migrate
    ```
6. Start the development server:
    ```sh
    bun run dev
    ```

## Quality Checks

Before opening a PR, make sure all checks pass:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
bun run format:check
bun run lint
bun run check
bun run build
```

Pre-commit hooks managed by **lefthook** automatically check staged files when you commit.

## Pull Request Workflow

1. Create a feature branch from `main` (e.g. `feat/short-description` or `fix/short-description`).
2. Keep commits focused and descriptive.
3. Never commit `.env` files, secrets, or local credentials.
4. Fill out the PR template and ensure CI checks are green before requesting review.
