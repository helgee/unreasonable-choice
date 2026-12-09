<!--
SPDX-FileCopyrightText: 2026 Helge Eichhorn <git@helgeeichhorn.de>

SPDX-License-Identifier: MPL-2.0
-->

<script lang="ts">
	import { Notes, Slide } from '@animotion/core';
</script>

<Slide class="h-full place-content-center place-items-center">
	<p class="mb-10 text-5xl font-bold">Lessons Learned</p>

	<ul class="space-y-6 text-left text-2xl text-zinc-300">
		<li class="fragment">
			<span class="font-bold text-white">The unreasonable choice is sometimes the right one</span>
			<span class="ml-3 text-zinc-400">— rewrite it in Rust, deliberately</span>
		</li>
		<li class="fragment">
			<span class="font-bold text-white">Let the compiler do the bookkeeping</span>
			<span class="ml-3 text-zinc-400">— make invalid states unrepresentable</span>
		</li>
		<li class="fragment">
			<span class="font-bold text-white">You don't have to choose two</span>
			<span class="ml-3 text-zinc-400">— one core: native, Python, browser</span>
		</li>
		<li class="fragment">
			<span class="font-bold text-white">Open source is people</span>
			<span class="ml-3 text-zinc-400">— projects need maintainers, not just users</span>
		</li>
		<li class="fragment">
			<span class="font-bold text-white">Rust is (not) perfect</span>
			<span class="ml-3 text-zinc-400">— do(n't) panic, unwrap and clone all the things</span>
		</li>
	</ul>

	<Notes>
		A few things I'd take home from all of this — not just for Lox, but for anyone building space
		software. One: the unreasonable choice is sometimes the right one; we did the "rewrite it in
		Rust" thing and it paid off. Two: let the compiler do the bookkeeping — time scales and frames
		are exactly the kind of thing humans get wrong. Three: you don't have to choose two; one Rust
		core gives you native speed, a Python API and the browser. Four: open source is people —
		poliastro didn't die from bad code, it died from losing its maintainers, so support the projects
		you depend on. And five, to keep us honest: Rust is not perfect, and neither is my code — there
		are still plenty of unwraps and clones in there.

		→ Thank you — and enjoy the rest of the day.
	</Notes>
</Slide>
