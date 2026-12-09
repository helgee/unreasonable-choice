# The Unreasonable Choice: Rewriting space software in Rust

Slides for a talk about [Lox](https://github.com/lox-space/lox), an astrodynamics
library written in Rust, and how it runs inside [NeXosim](https://github.com/asynchronics/nexosim)
simulations.

The deck is a [SvelteKit](https://svelte.dev/docs/kit) app built with
[Animotion](https://animotion.pages.dev). The interactive demos (the orbit
playground, the time scales and the NeXosim spacecraft bench) run Lox and NeXosim
in the browser. Both are compiled to WebAssembly from the Rust crate in [`wasm/`](wasm).

## Prerequisites

- [Rust](https://rustup.rs) 1.85 or newer (the crate uses edition 2024), with the
  WebAssembly target installed:
  ```sh
  rustup target add wasm32-unknown-unknown
  ```
- [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/)
- [Node.js](https://nodejs.org) and [pnpm](https://pnpm.io/installation)

## Running the presentation

```sh
pnpm wasm      # compile the Rust crate in wasm/ to wasm/pkg
pnpm install   # install JS dependencies (links wasm/pkg as `talk-wasm`)
pnpm dev       # rebuild the wasm module in debug mode and start the dev server
```

Then open the URL Vite prints (usually <http://localhost:5173>).

`pnpm dev` rebuilds the WebAssembly module in debug mode each time it starts. Debug
builds are much slower. The NeXosim demo runs best with the optimised build, so for
the actual talk use a production build:

```sh
pnpm wasm      # optimised (release) wasm build
pnpm build     # static site in build/
pnpm preview   # serve it locally
```

The `build/` folder is a static site that works offline, so you can serve it with
any static file server.

## Presenting

The deck is built on [reveal.js](https://revealjs.com), so its usual keyboard
shortcuts apply:

| Key                  | Action                              |
| -------------------- | ----------------------------------- |
| `→` / `Space`        | Next slide or step                  |
| `←`                  | Previous slide or step              |
| `S`                  | Speaker view with notes and a timer |
| `Esc` / `O`          | Slide overview                      |
| `F`                  | Fullscreen                          |

Each slide's speaker notes are in the `<Notes>` block of its file.

## Project layout

```
src/routes/+page.svelte   slide order
src/lib/slides/           one component per slide
src/lib/kerolox/          Three.js/Threlte widgets (Earth, orbits, settings panel)
src/lib/assets/           images used on slides
wasm/                     Rust crate wrapping Lox and NeXosim for the browser
```

## License

The source files are licensed under [MPL-2.0](https://mozilla.org/MPL/2.0/) unless
their SPDX header or `.license` file says otherwise.
