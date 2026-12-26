# cupcake Design System

Quiet, high-craft studio neutrality inspired by Apple HIG clarity. **Stone & Deep Pine Emerald** light mode by default, shared across auth, onboarding, 3D avatar studio, contacts, and chat.

## Principles

1. **Light mode default.** The app opens in crisp botanical light mode (`color-scheme: light`). Dark mode is opt-in via `.dark` on `<html>`.
2. **Calm surfaces, crisp hierarchy.** Content sits directly on the stone canvas with generous whitespace and clear type scale. Avoid nested card-inside-card boxes and decorative borders.
3. **One focal moment per surface.** On auth pages, the sculpted animated artwork carries depth and warmth while the form stays sharp and legible.
4. **Declare elevation once.** Use either a hairline border or a soft offset shadow—never both on the same plane.
5. **Honest motion.** Subtle, GPU-composited motion (`transform`, `opacity`, `translate`, `rotate`) with exponential ease-out and full `prefers-reduced-motion: reduce` support.
6. **Unique SVG IDs.** Always prefix `<defs>` gradient IDs with Svelte 5's `$props.id()` inside reusable SVG components so responsive duplicate instances never collide on `url(#...)`.

## Color Tokens

Defined as semantic CSS custom properties in `resources/css/app.css` and exposed via `@theme inline`.

| Token             | Light (Default) | Dark (`.dark`) | Usage                                   |
| ----------------- | --------------- | -------------- | --------------------------------------- |
| `canvas`          | `#F6F7F5`       | `#0C100E`      | Soft alabaster stone background         |
| `surface`         | `#FFFFFF`       | `#141A17`      | Inputs, elevated sheets, controls       |
| `surface-subtle`  | `#ECEEE9`       | `#1D2521`      | Secondary fills, pills, hover states    |
| `ink`             | `#121814`       | `#F1F4F1`      | Primary text                            |
| `ink-muted`       | `#5B655E`       | `#93A198`      | Labels, hints, secondary links          |
| `line`            | `#DCE1DA`       | `#28332C`      | Hairline borders & dividers             |
| `line-strong`     | `#BCC4B9`       | `#39483E`      | Hover border emphasis                   |
| `primary`         | `#174D3A`       | `#6EC49C`      | Deep pine emerald CTA fill              |
| `primary-hover`   | `#113B2C`       | `#8BD3B1`      | Primary hover state                     |
| `primary-ink`     | `#FFFFFF`       | `#0C100E`      | Primary CTA text                        |
| `accent`          | `#174D3A`       | `#6EC49C`      | Focus rings, active links, brand accent |
| `sand`            | `#E3B878`       | `#E3B878`      | Secondary warm artwork accent           |
| `danger`          | `#C62828`       | `#F87171`      | Validation & auth errors                |
| `danger-surface`  | `#FDF2F2`       | `#2A1414`      | Error alert tint                        |
| `success`         | `#1B6B46`       | `#6EC49C`      | Confirmation & status messages          |
| `success-surface` | `#EEF7F2`       | `#10241B`      | Success alert tint                      |

## Typography

- **Primary font:** `Instrument Sans`, falling back to `-apple-system, BlinkMacSystemFont, 'SF Pro Text', ui-sans-serif, system-ui, sans-serif`.
- **Headings:** Tight tracking (`-0.025em`), balanced line wrap, font-weight `600`.
- **Body / Controls:** `15px` (`0.9375rem`) with `1.5` line height.
- **Data / Codes:** `tabular-nums` for timers, counters, and numeric readouts.

## Radii & Spacing

- Inputs & buttons: `12px` (`rounded-xl`)
- Alerts & compact surfaces: `12px`–`16px` (`rounded-xl` / `rounded-2xl`)
- Featured panels / art frames: `28px` (`rounded-[28px]`)
- Auth form measure: `max-w-[380px]`, vertical field gap `16px` (`space-y-4`)

## Routing Convention

- `GET /` renders `auth/Login` directly for guests, and `Welcome` once authenticated.
- `GET /login` redirects authenticated users back to `/`.
