# cupcake Auth & Design System Foundation

**Date:** 2026-12-26
**Status:** Approved

## Scope

1. **Apple-inspired minimal design tokens** (`resources/css/app.css`, documented in `DESIGN.md`) with automatic light/dark polarity via CSS custom properties and `@theme inline`.
2. **Reusable Svelte 5 UI primitives** (`resources/js/components/ui/`): `Button`, `Input`, `PasswordInput`, `Checkbox`, `Alert`, `Surface`, `Divider`, `BrandMark`.
3. **Reusable animated abstract artwork** (`resources/js/components/art/AbstractGlassArt.svelte`): layered translucent refracted glass ribbons, slow GPU-composited drift, desktop pointer parallax, and full `prefers-reduced-motion` support (no SVG `feTurbulence` grain).
4. **Shared AuthLayout** (`resources/js/layouts/AuthLayout.svelte`): asymmetric desktop split with silent inset glass art panel, compact art band on mobile.
5. **Auth pages** (`resources/js/pages/auth/`):
    - `Login.svelte` (`GET/POST /login`, throttled 5 attempts/min, remember me, status banner)
    - `Register.svelte` (`GET/POST /register`, name, email, password, confirm password)
    - `ForgotPassword.svelte` (`GET/POST /forgot-password`, sends queued reset link, constant non-enumerating status message)
    - `ResetPassword.svelte` (`GET /reset-password/{token}`, `POST /reset-password`, read-only email for password managers, token validation error surfaced on `email`)
6. **Laravel Rust `0.5` backend**:
    - `From<&User> for Address` in `src/models/user.rs` for queued password reset mail.
    - Handlers in `src/http/handlers/auth.rs` and `src/http/handlers/passwords.rs` using `#[laravel::auth::page(login | home | reset_password)]`, `Auth<User>`, `Passwords<User>`, `Valid<T>`, and `RedirectIfAuthenticated` / `Authenticate` middleware.
    - Shared `auth.user` (`Option<User>`) in `HandleInertiaRequests::share` with `encrypt_history(true)` and `clear_history()` on logout.
    - Feature tests in `tests/auth.rs` covering login, invalid login, registration, logout, forgot password, and password reset.
