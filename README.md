# familyOS

Full-stack **Laravel Rust** application powered by **Inertia v3**, **Svelte 5**, **Tailwind CSS v4**, **PostgreSQL**, and **Bun**.

## Stack

- **Backend:** Laravel Rust `0.5` (Rust edition 2024, Tokio/Axum)
- **Database:** PostgreSQL 16+
- **Frontend:** Inertia v3 + Svelte 5 (runes, TypeScript) + Tailwind CSS v4 + Vite Plus
- **Package Manager / Runner:** Bun
- **Code Quality:** `rustfmt`, `clippy`, `eslint` (`eslint-plugin-svelte`), `prettier` (`prettier-plugin-svelte`, `prettier-plugin-tailwindcss`), `svelte-check`
- **Git Hooks:** `lefthook`

## Getting Started

1. Copy `.env.example` to `.env` and configure your local `DATABASE_URL`.
2. Generate an app key if missing:
    ```sh
    laravel key:generate
    ```
3. Install frontend dependencies and git hooks:
    ```sh
    bun install
    bunx lefthook install
    ```
4. Run database migrations:
    ```sh
    laravel migrate
    ```
5. Start the development environment (server, queue worker, and Vite dev server):
    ```sh
    bun run dev
    ```

## Scripts

### Frontend & Quality

| Command                                   | Description                                    |
| ----------------------------------------- | ---------------------------------------------- |
| `bun run dev`                             | Run backend, queue worker, and Vite dev server |
| `bun run build`                           | Build production frontend assets               |
| `bun run build:ssr`                       | Build client and SSR bundles                   |
| `bun run check`                           | Run `svelte-check` diagnostics                 |
| `bun run lint` / `bun run lint:fix`       | Run ESLint                                     |
| `bun run format` / `bun run format:check` | Format or verify formatting with Prettier      |

### Rust

| Command                                       | Description                                     |
| --------------------------------------------- | ----------------------------------------------- |
| `bun run rust:check`                          | Run `cargo check --all-targets`                 |
| `bun run rust:fmt` / `bun run rust:fmt:check` | Format or verify formatting with `rustfmt`      |
| `bun run rust:clippy`                         | Run `cargo clippy --all-targets -- -D warnings` |
| `bun run rust:test`                           | Run `cargo test`                                |

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for setup details and PR workflow guidelines.
