<script lang="ts">
	import { Notes, Slide } from '@animotion/core';

	const phases = [
		{ id: '0/A', name: 'Concept & feasibility' },
		{ id: 'B', name: 'Preliminary definition' },
		{ id: 'C/D', name: 'Design, build & test' },
		{ id: 'E', name: 'Operations' },
		{ id: 'F', name: 'Disposal' }
	];
</script>

<Slide class="h-full place-content-center place-items-center px-16">
	<p class="text-4xl font-bold">Where does Lox fit?</p>

	<div class="mt-10 w-full max-w-5xl text-left">
		<!-- ECSS phases -->
		<div class="grid grid-cols-5 gap-2 text-center">
			{#each phases as p}
				<div class="rounded-lg border border-zinc-700 bg-zinc-900 px-2 py-3">
					<p class="font-mono text-xl font-bold text-white">{p.id}</p>
					<p class="text-sm text-zinc-400">{p.name}</p>
				</div>
			{/each}
		</div>

		<!-- Tool lanes, each spanning the phases where it is used -->
		<div class="mt-6 grid grid-cols-5 gap-2 text-base">
			<div class="fragment col-span-3 col-start-1 rounded-lg border border-sky-500/50 bg-sky-950/30 px-4 py-2">
				<span class="font-bold text-sky-300">Mission analysis</span>
				<span class="text-zinc-400"> — orbits, coverage, contacts, link & power budgets</span>
			</div>
		</div>
		<div class="mt-2 grid grid-cols-5 gap-2 text-base">
			<div class="fragment col-span-3 col-start-3 rounded-lg border border-violet-500/50 bg-violet-950/30 px-4 py-2">
				<span class="font-bold text-violet-300">System & ops simulators</span>
				<span class="text-zinc-400"> — SVF, OPSSIM · SIMULUS, SimTG, NeXosim</span>
			</div>
		</div>
		<div class="mt-2 grid grid-cols-5 gap-2 text-base">
			<div class="fragment col-span-2 col-start-4 rounded-lg border border-emerald-500/50 bg-emerald-950/30 px-4 py-2">
				<span class="font-bold text-emerald-300">Flight dynamics</span>
				<span class="text-zinc-400"> — OD, planning, ops</span>
			</div>
		</div>

		<div class="fragment mt-8 rounded-xl border border-orange-500/50 bg-orange-950/20 px-6 py-4 text-center text-xl">
			<span class="font-bold" style="color: #f74c00;">Lox</span>
			<span class="text-zinc-300">
				— one library for the astrodynamics shared by all three, from the first trade-off to
				operations
			</span>
		</div>
	</div>

	<Notes>
		Before we dive in, let me place Lox in the bigger picture of developing a space mission. In
		ECSS terms, mission analysis dominates phases 0 to B: we design the orbit, check coverage,
		ground station contacts, link and power budgets — and iterate with the spacecraft design. From
		phase C onwards, your world takes over: system simulators, software validation facilities, and
		later operational simulators. And in phase E, flight dynamics takes the baton for orbit
		determination and manoeuvre planning. The interesting observation is that all three need the
		same astrodynamics core — time scales, frames, propagation, visibility — and historically each
		of them re-implemented it, often in a different language. That is the gap Lox wants to fill:
		one core that runs in a notebook, a backend, a browser — and, as I'll show at the end, inside
		a NeXosim simulator.

		(Keep this to about a minute.)
	</Notes>
</Slide>
