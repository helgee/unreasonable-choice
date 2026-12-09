<!--
SPDX-FileCopyrightText: 2026 Helge Eichhorn <git@helgeeichhorn.de>

SPDX-License-Identifier: MPL-2.0
-->

<script lang="ts">
	import { overview } from '$lib/overview.svelte';
	import { Slide, Notes } from '@animotion/core';
	import { T, Canvas } from '@threlte/core';
	import { Gizmo, OrbitControls } from '@threlte/extras';
	import { WebGLRenderer } from 'three';
	import { Earth, KeplerianOrbit } from '$lib/kerolox';
	import { KeplerianSettings } from '$lib/kerolox';
	import initWasm, { sunDirection } from 'talk-wasm';

	await initWasm();

	// Today's Sun direction from Lox (ICRF), mapped to scene axes (x, z, -y).
	const s = sunDirection(new Date().toISOString());
	const sunDir: [number, number, number] = [s[0], s[2], -s[1]];

	let semiMajorAxis = $state(24464);
	let eccentricity = $state(0.7311);
	let inclination = $state(7.0);
	let raan = $state(57.7);
	let argPeriapsis = $state(178.1);
	let trueAnomaly = $state(25.4);
	let withEquatorialPlane = $state(false);
	let withOrbitalPlane = $state(false);
	let color = $state('#e92093');

	// The slide may mount while hidden (overview, reload): only create the canvas once its
	// container has a real size, otherwise WebGL falls back to 300×150 and stays there.
	let cw = $state(0);
	let ch = $state(0);
</script>

<Slide class="h-full p-0">
	<div class="absolute inset-0" bind:clientWidth={cw} bind:clientHeight={ch}>
		{#if cw > 0 && ch > 0 && !overview.active}
		<Canvas
			createRenderer={(canvas) => {
				return new WebGLRenderer({
					canvas,
					logarithmicDepthBuffer: true
				});
			}}
		>
			<T.GridHelper args={[1e5, 1e1]} visible={withEquatorialPlane} />

			<T.PerspectiveCamera makeDefault position={[0, 0, 7e4]} far={1e12}>
				<OrbitControls>
					<Gizmo />
				</OrbitControls>
			</T.PerspectiveCamera>

			<T.AmbientLight intensity={2} />

			<Earth textureUrl="/Earth-color.jpg" sunDirection={sunDir} />
			<KeplerianOrbit
				{semiMajorAxis}
				{eccentricity}
				{inclination}
				{raan}
				{argPeriapsis}
				{trueAnomaly}
				{color}
				{withOrbitalPlane}
				name="Sat1"
			/>
		</Canvas>
		{/if}
	</div>

	<KeplerianSettings
		bind:semiMajorAxis
		bind:eccentricity
		bind:inclination
		bind:raan
		bind:argPeriapsis
		bind:trueAnomaly
		bind:color
		bind:withEquatorialPlane
		bind:withOrbitalPlane
	/>

	<Notes>
		Cold open — don't introduce it, just play. Drag the globe around, crank the eccentricity, tilt
		the inclination. "Every orbit you see is computed by a Rust astrodynamics library, compiled to
		WebAssembly, running in the browser tab you're watching right now — and the Sun is where Lox
		says it is today." Drag to rotate, scroll to zoom.

		→ So who builds something like this, and why? Let me introduce myself properly.
	</Notes>
</Slide>
