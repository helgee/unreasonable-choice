<script lang="ts">
	import { Notes, Slide } from '@animotion/core';

	const items = [
		['Expressive type system', 'make invalid states unrepresentable'],
		['Excellent tooling', 'cargo, rustfmt, clippy — out of the box'],
		['Operator overloading', 'vector math that still looks like math'],
		['Portability, small runtime', 'server, notebook, browser, embedded'],
		['Memory safety without GC', 'borrow checker > heisenbugs'],
		['Interactivity?', 'PyO3 + wasm-bindgen']
	];
</script>

<Slide class="h-full place-content-center place-items-center">
	<p class="text-5xl font-bold">Shopping List</p>
	<ul class="mt-10 space-y-4 text-left text-2xl">
		{#each items as [item, why]}
			<li class="fragment">
				<span class="font-bold text-white">{item}</span>
				<span class="ml-3 text-zinc-400">— {why}</span>
			</li>
		{/each}
	</ul>

	<Notes>
		When we had to replace poliastro, this was my shopping list. An expressive type system, because
		a better domain model makes software easier and safer to use — I want the compiler to do the
		bookkeeping. Excellent tooling, which Rust has out of the box. Operator overloading, because I
		want vector math to look like math. Portability and a small runtime: I've built this kind of
		framework in Python, Fortran and Julia, and I want my algorithms to run everywhere without
		making users download LLVM. Memory safety, ideally without a GC — the borrow checker beats
		debugging non-deterministic memory bugs every day. And the big question mark, interactivity.
		Rust has no REPL, and a Python API was a hard requirement. Enter PyO3: I built a Python module
		in Rust within an hour, and that pushed me over the edge. We wrote a new Python library without
		writing a single line of Python.
	</Notes>
</Slide>
