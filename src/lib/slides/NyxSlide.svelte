<script lang="ts">
	import { Notes, Slide } from '@animotion/core';
</script>

<Slide class="h-full place-content-center place-items-center px-16">
	<p class="text-4xl font-bold">Rust has already been to the Moon</p>

	<div class="mt-10 grid w-full max-w-5xl grid-cols-2 gap-8 text-left text-xl">
		<div class="rounded-xl border border-zinc-700 bg-zinc-900 p-6">
			<p class="text-2xl font-bold text-white">Nyx</p>
			<ul class="mt-4 space-y-3 text-zinc-300">
				<li>The original Rust astrodynamics stack</li>
				<li><span class="text-white">Flight heritage:</span> Firefly Blue Ghost 1</li>
				<li><span class="text-white">Focus:</span> high-fidelity navigation &amp; OD</li>
				<li><span class="text-white">License:</span> Nyx AGPL-3.0, ANISE &amp; hifitime MPL-2.0</li>
			</ul>
		</div>
		<div class="rounded-xl border border-orange-500/40 bg-orange-950/10 p-6">
			<p class="text-2xl font-bold" style="color: #f74c00;">Lox</p>
			<ul class="mt-4 space-y-3 text-zinc-300">
				<li>Young — alpha, but in production use</li>
				<li><span class="text-white">Focus:</span> mission analysis &amp; ground segment — visibility, link &amp; power budgets</li>
				<li><span class="text-white">Interfaces:</span> Rust, Python, WebAssembly</li>
				<li><span class="text-white">License:</span> MPL-2.0 throughout</li>
			</ul>
		</div>
	</div>

	<div class="fragment mt-10 text-2xl text-zinc-300">
		Not competitors — <span class="text-white">friends</span>: hifitime, ANISE, Nyx, Lox, NeXosim …
		<span class="text-white">the open-source Rust space ecosystem is growing</span>
	</div>

	<Notes>
		You asked how Lox compares to Nyx, and the best answer starts with a celebration: Rust has
		already been to the Moon. Nyx is the original Rust astrodynamics crate by Chris
		Rabotin, and together with ANISE — a SPICE replacement — and hifitime it flew on Firefly's Blue
		Ghost lunar lander. That is real flight heritage which Lox does not have, and I always give it a
		shout-out. The differences are mostly about focus and shape. Nyx is centred on high-fidelity
		navigation and orbit determination. Lox grew out of mission analysis for constellations and the
		ground segment: visibility, link budgets, power — and its design goal is to run everywhere,
		including the browser. Licensing is a real consideration for
		companies: the Nyx core is AGPL, whereas its foundation crates and all of Lox are MPL-2.0, so
		you can link them into proprietary products. And a design difference: Lox encodes time scales
		in the type system where possible. Honestly, the Rust space ecosystem is small enough that we
		should be borrowing from each other rather than competing — and NeXosim is part of that same
		ecosystem.

		→ Which brings me to the fun part: what happens when two of these projects meet.
	</Notes>
</Slide>
