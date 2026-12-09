<script lang="ts">
	import { overview } from '$lib/overview.svelte';
	import { Notes, Slide } from '@animotion/core';
	import { T, Canvas } from '@threlte/core';
	import { OrbitControls, MeshLineGeometry, MeshLineMaterial } from '@threlte/extras';
	import { WebGLRenderer, Vector3 } from 'three';
	import { onDestroy } from 'svelte';
	import initWasm, { Bench } from 'talk-wasm';
	import { Earth } from '$lib/kerolox';

	type Sat = { itrf: number[]; lat: number; lon: number; alt: number; sunlit: boolean; sun_itrf: number[] };
	type Link = { station: string; elevation_deg: number; range_km: number; fspl_db: number; rate_mbps: number; in_contact: boolean };
	type LogEvent = { time: string; source: string; message: string; kind: string };
	type Snapshot = { utc: string; tai: string; tdb: string; sat?: Sat; soc: number; storageGbit: number; imaging: boolean; loadW: number; links: Link[]; events: LogEvent[] };

	const STATIONS = [
		{ name: 'Svalbard', lon: 15.39, lat: 78.23, alt: 0, minElevation: 5 },
		{ name: 'Troll', lon: 2.54, lat: -72.01, alt: 0, minElevation: 5 }
	];
	const CONFIG = { startUtc: '2026-12-10T09:00:00Z', altitudeKm: 550, ltanHours: 10, ltanMinutes: 30, stepS: 10, stations: STATIONS };
	const STORAGE_GBIT = 64;
	const KM = 1e-3;

	// ITRF (m) -> Three.js (km), Y-up convention (x, z, -y).
	const toThree = (p: number[]) => new Vector3(p[0] * KM, p[2] * KM, -p[1] * KM);
	function geodeticToThree(lonDeg: number, latDeg: number, rKm = 6378.137) {
		const lon = (lonDeg * Math.PI) / 180, lat = (latDeg * Math.PI) / 180;
		return toThree([rKm * 1e3 * Math.cos(lat) * Math.cos(lon), rKm * 1e3 * Math.cos(lat) * Math.sin(lon), rKm * 1e3 * Math.sin(lat)]);
	}
	const stationPos = STATIONS.map((s) => geodeticToThree(s.lon, s.lat, 6400));

	await initWasm();
	let bench = new Bench(CONFIG);
	let snap = $state<Snapshot>(bench.advance(0));
	let trail = $state<Vector3[]>([]);
	let log = $state<LogEvent[]>([]);
	let running = $state(new URLSearchParams(location.search).has('autorun'));
	let speed = $state(300);
	let offline = $state(STATIONS.map(() => false));
	let arrayHealth = $state(1);

	function ingest(s: Snapshot) {
		snap = s;
		if (s.sat) trail = [...trail.slice(-1500), toThree(s.sat.itrf)];
		if (s.events.length) log = [...s.events.reverse(), ...log].slice(0, 9);
	}

	let raf = 0;
	let last = 0;
	function frame(t: number) {
		const dt = last ? Math.min((t - last) / 1000, 0.1) : 0;
		last = t;
		if (running && dt > 0) ingest(bench.advance(dt * speed));
		raf = requestAnimationFrame(frame);
	}
	raf = requestAnimationFrame(frame);
	onDestroy(() => {
		cancelAnimationFrame(raf);
		bench.free();
	});

	function reset() {
		bench.free();
		bench = new Bench(CONFIG);
		trail = [];
		log = [];
		offline = STATIONS.map(() => false);
		arrayHealth = 1;
		ingest(bench.advance(0));
	}
	function toggleStation(i: number) {
		offline[i] = !offline[i];
		bench.setStationEnabled(i, !offline[i]);
	}
	function setArray(h: number) {
		arrayHealth = h;
		bench.setArrayHealth(h);
	}

	let satPos = $derived(snap.sat ? toThree(snap.sat.itrf) : new Vector3());
	// Sun direction from Lox (ITRF unit vector), mapped to scene axes like everything else.
	let sunDir = $derived<[number, number, number]>(
		snap.sat ? [snap.sat.sun_itrf[0], snap.sat.sun_itrf[2], -snap.sat.sun_itrf[1]] : [1, 0, 0]
	);
	let linkByName = $derived(Object.fromEntries(snap.links.map((l) => [l.station, l])));
	const kindColor: Record<string, string> = { aos: 'text-emerald-400', los: 'text-zinc-400', eclipse: 'text-sky-400', fault: 'text-red-400', info: 'text-amber-300' };

	// The slide may mount while hidden (overview, reload): only create the canvas once its
	// container has a real size, otherwise WebGL falls back to 300×150 and stays there.
	let cw = $state(0);
	let ch = $state(0);
</script>

<Slide class="h-full p-0">
	<div class="absolute inset-0 grid grid-cols-[1fr_30rem] grid-rows-1">
		<div class="relative h-full min-h-0" data-id="globe">
			<div class="absolute inset-0" bind:clientWidth={cw} bind:clientHeight={ch}>
			{#if cw > 0 && ch > 0 && !overview.active}
			<Canvas createRenderer={(canvas) => new WebGLRenderer({ canvas, antialias: true, logarithmicDepthBuffer: true })}>
				<T.PerspectiveCamera makeDefault position={[9000, 12000, 22000]} far={1e7}>
					<OrbitControls enableDamping />
				</T.PerspectiveCamera>
				<T.AmbientLight intensity={2.2} />
				<Earth textureUrl="/Earth-color.jpg" sunDirection={sunDir} />

				{#each stationPos as p, i}
					<T.Mesh position={[p.x, p.y, p.z]}>
						<T.SphereGeometry args={[120, 16, 16]} />
						<T.MeshBasicMaterial color={offline[i] ? '#ef4444' : linkByName[STATIONS[i].name]?.in_contact ? '#34d399' : '#fbbf24'} />
					</T.Mesh>
					{#if linkByName[STATIONS[i].name]?.in_contact}
						<T.Mesh>
							<MeshLineGeometry points={[p, satPos]} />
							<MeshLineMaterial color="#34d399" width={3} attenuate={false} />
						</T.Mesh>
					{/if}
				{/each}

				{#if trail.length > 1}
					<T.Mesh>
						<MeshLineGeometry points={trail} />
						<MeshLineMaterial color="#e92093" width={2} attenuate={false} opacity={0.8} transparent />
					</T.Mesh>
				{/if}
				<T.Mesh position={[satPos.x, satPos.y, satPos.z]}>
					<T.SphereGeometry args={[150, 16, 16]} />
					<T.MeshBasicMaterial color={snap.sat?.sunlit ? '#ffffff' : '#64748b'} />
				</T.Mesh>
			</Canvas>
			{/if}
			</div>
		</div>

		<!-- Telemetry & controls -->
		<div class="flex flex-col gap-3 overflow-hidden border-l border-zinc-800 bg-zinc-950/90 p-5 text-left text-sm">
			<div class="font-mono text-xs leading-relaxed text-zinc-400">
				<p><span class="text-sky-400">UTC</span> {snap.utc}</p>
				<p><span class="text-zinc-500">TAI</span> {snap.tai}</p>
				<p><span class="text-zinc-500">TDB</span> {snap.tdb}</p>
			</div>

			<div class="flex flex-wrap gap-2">
				<button class="rounded bg-sky-600 px-3 py-1 font-bold text-white" onclick={() => (running = !running)}>{running ? '❚❚ Pause' : '▶ Run'}</button>
				{#each [60, 300, 1200] as s}
					<button class="rounded px-2 py-1 {speed === s ? 'bg-zinc-200 text-zinc-900' : 'bg-zinc-800 text-zinc-300'}" onclick={() => (speed = s)}>{s}×</button>
				{/each}
				<button class="rounded bg-zinc-800 px-2 py-1 text-zinc-300" onclick={reset}>↺</button>
			</div>

			{#if snap.sat}
				<p class="font-mono text-xs text-zinc-300">
					{snap.sat.lat.toFixed(1)}°, {snap.sat.lon.toFixed(1)}° · {(snap.sat.alt / 1000).toFixed(0)} km ·
					<span class={snap.sat.sunlit ? 'text-amber-300' : 'text-sky-400'}>{snap.sat.sunlit ? '☀ sunlit' : '● eclipse'}</span>
				</p>
			{/if}

			<div>
				<p class="text-xs text-zinc-400">Battery {(snap.soc * 100).toFixed(0)} % · load {snap.loadW.toFixed(0)} W</p>
				<div class="mt-1 h-2 rounded bg-zinc-800"><div class="h-2 rounded {snap.soc < 0.3 ? 'bg-red-500' : 'bg-emerald-500'}" style="width: {snap.soc * 100}%"></div></div>
			</div>
			<div>
				<p class="text-xs text-zinc-400">Mass memory {snap.storageGbit.toFixed(1)} / {STORAGE_GBIT} Gbit · payload {snap.imaging ? 'imaging' : 'idle'}</p>
				<div class="mt-1 h-2 rounded bg-zinc-800"><div class="h-2 rounded bg-violet-500" style="width: {(snap.storageGbit / STORAGE_GBIT) * 100}%"></div></div>
			</div>

			<table class="w-full font-mono text-xs">
				<tbody>
					{#each STATIONS as s, i}
						{@const l = linkByName[s.name]}
						<tr class={l?.in_contact ? 'text-emerald-300' : 'text-zinc-500'}>
							<td class="py-0.5">
								<button class="w-full rounded px-1 text-left {offline[i] ? 'bg-red-900/60 text-red-300' : 'bg-transparent hover:bg-zinc-800'}" title="Toggle station outage" onclick={() => toggleStation(i)}>{s.name}</button>
							</td>
							<td class="text-right">{l ? l.elevation_deg.toFixed(0) : '–'}°</td>
							<td class="text-right">{l?.in_contact ? `${l.rate_mbps.toFixed(0)} Mb/s` : ''}</td>
						</tr>
					{/each}
				</tbody>
			</table>

			<div class="flex items-center gap-2 text-xs text-zinc-400">
				Solar array
				{#each [1, 0.5, 0.2] as h}
					<button class="rounded px-2 py-0.5 {arrayHealth === h ? (h < 1 ? 'bg-red-700 text-white' : 'bg-zinc-200 text-zinc-900') : 'bg-zinc-800 text-zinc-300'}" onclick={() => setArray(h)}>{h * 100}%</button>
				{/each}
			</div>

			<div class="flex-1 overflow-hidden border-t border-zinc-800 pt-2 font-mono text-[11px] leading-snug">
				{#each log as e}
					<p class="truncate"><span class="text-zinc-500">{e.time.slice(11, 19)}</span> <span class={kindColor[e.kind] ?? 'text-zinc-300'}>{e.source}</span> {e.message}</p>
				{/each}
			</div>
		</div>
	</div>

	<Notes>
		Intro (audio): a small spacecraft bench in NeXosim whose models get their flight dynamics from
		Lox — Dynamics (J2 propagation, ICRF→ITRF, analytical Sun/eclipse), ground stations (elevation,
		path loss → data rate), OBC (payload, mass memory, safe mode), Power (array, battery). NeXosim's
		MonotonicTime is TAI and Lox speaks TAI natively, so the time mapping is exact — no leap
		seconds. Lox types implement serde, so the propagator lives directly in the model state and
		save/restore just works. NeXosim falls back to a single-threaded executor on wasm, so Lox and
		NeXosim compile into one 785 KB WebAssembly module running in this tab.

		Live demo. Press run; the sim advances on every animation frame by real time × speed. Show:
		AOS/LOS at Svalbard and Troll, eclipses greying out the spacecraft, the mass memory filling in
		daylight and draining during passes. Then inject faults: take Svalbard offline and watch the
		memory saturate; degrade the solar array to 20 % and watch the OBC drop into safe mode as the
		battery runs down. Everything on screen — propagation, frames, Sun, elevation, path loss, and
		the discrete-event scheduling — runs in one WebAssembly module in this tab.

		Staging: start it running at 300×, narrate one orbit (eclipse, imaging, a pass over Svalbard and the dump). Then take Svalbard offline: the memory climbs higher, but Troll alone almost keeps up — that's why you have two polar stations. Take Troll offline too and watch the memory fill up and imaging stop. Then drop the solar array to 20 % and let the room watch the battery drain until safe mode kicks in. Say out loud: NeXosim being open source is what made this possible in an afternoon.
	</Notes>
</Slide>

<style>
	/* The presentation theme styles <button>; let Tailwind classes win here. */
	/* In the lowest-priority layer so Tailwind utilities still win. */
	@layer reset {
		button {
			cursor: pointer;
			border: none;
			font: inherit;
			color: inherit;
		}
	}
</style>
