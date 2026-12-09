<script lang="ts">
	import { Code, Notes, Slide } from '@animotion/core';

	// Time-scale graph (after the SOFA diagram), drawn natively so it stays readable.
	// Each row: a scale on the main chain, the link to the next one, and an optional
	// relativistic coordinate-time sibling.
	const chain = [
		{ scale: 'UT1', link: 'ΔUT1 · Earth orientation data' },
		{ scale: 'UTC', link: 'leap seconds (37 s today)' },
		{ scale: 'TAI', link: '+ 32.184 s' },
		{ scale: 'TT', side: 'TCG', sideLink: 'rate', link: 'periodic, ~1.7 ms' },
		{ scale: 'TDB', side: 'TCB', sideLink: 'rate' }
	];

	const types = `struct Time<T: TimeScale> {
    scale: T,
    delta: TimeDelta, // seconds + attoseconds since J2000
}

trait Offset<Origin, Target> {
    fn offset(&self, origin: Origin, target: Target,
              delta: TimeDelta) -> TimeDelta;
}`;

	const usage = `let tai: Time<Tai> = utc.to_time();
let tdb: Time<Tdb> = tai.to_scale(Tdb);

let dt = tdb - tai;
//       ^^^^^^^^^ error[E0308]: mismatched types`;
</script>

<Slide class="h-full place-content-center px-12">
	<div class="grid grid-cols-[3fr_2fr] items-center gap-10 text-left">
		<div class="flex flex-col gap-6">
			<Code autoIndent={false}
				lang="rust"
				theme="poimandres"
				code={types}
				options={{ duration: 0, stagger: 0, containerStyle: false }}
			/>
			<div class="fragment">
				<Code autoIndent={false}
					lang="rust"
					theme="poimandres"
					code={usage}
					options={{ duration: 0, stagger: 0, containerStyle: false }}
				/>
			</div>
		</div>
		<div class="flex flex-col items-start font-mono" aria-label="Relationships between time scales">
			{#each chain as c}
				<div class="flex items-center gap-3">
					<span class="w-24 rounded-lg border border-sky-500/60 bg-sky-950/40 py-2 text-center text-2xl font-bold text-sky-300">{c.scale}</span>
					{#if c.side}
						<span class="text-base text-zinc-500">── {c.sideLink} ──</span>
						<span class="w-24 rounded-lg border border-violet-500/60 bg-violet-950/40 py-2 text-center text-2xl font-bold text-violet-300">{c.side}</span>
					{/if}
				</div>
				{#if c.link}
					<div class="flex h-12 items-center">
						<span class="ml-12 h-full border-l-2 border-zinc-600"></span>
						<span class="ml-6 text-base text-zinc-400">{c.link}</span>
					</div>
				{/if}
			{/each}
		</div>
	</div>

	<Notes>
		A short example of how Rust helps us write better code: the zoo of astronomical time scales.
		On the right is how they relate, after the SOFA diagram — UTC with its leap seconds, TAI, TT, the
		relativistic TCG and TCB, TDB, and UT1 which depends on Earth orientation data. In Lox the
		time scale is a type parameter, so subtracting a TDB time from a TAI time is a compile error
		rather than a 32-second bug in your ground station pass predictions. Conversions go through
		Offset providers, which is also where the EOP data for UT1 plugs in. If you want to go deeper,
		Angus Morrison gave an excellent talk about this at RustNation. And keep TAI in mind — it comes
		back in the NeXosim demo.

		→ And because it's Rust, the same core runs everywhere — with the same API.
	</Notes>
</Slide>
