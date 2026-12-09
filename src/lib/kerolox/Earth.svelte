<!--
SPDX-FileCopyrightText: 2026 Helge Eichhorn <git@helgeeichhorn.de>

SPDX-License-Identifier: MPL-2.0
-->

<script lang="ts">
	import { Origin } from 'talk-wasm';
	import { T } from '@threlte/core';
	import { useTexture } from '@threlte/extras';
	import { AdditiveBlending, BackSide, SRGBColorSpace, Vector3 } from 'three';

	interface Props {
		textureUrl?: string;
		/** Direction towards the Sun in scene coordinates (need not be normalised). */
		sunDirection?: [number, number, number];
		/** Render the atmosphere rim glow. */
		atmosphere?: boolean;
	}

	let { textureUrl, sunDirection = [1, 0.25, 0.4], atmosphere = true }: Props = $props();

	const earth = new Origin('Earth');
	// WASM returns meters, Three.js scene uses km
	const meanRadius = earth.mean_radius() / 1000;
	$effect(() => () => {
		earth.free();
	});

	// Uniform objects are created once and mutated, so the shaders never recompile.
	const sun = { value: new Vector3() };
	$effect(() => {
		sun.value.set(...sunDirection).normalize();
	});

	// Shared GLSL: three.js chunks for the logarithmic depth buffer used by the canvases.
	const vertex = /* glsl */ `
		#include <common>
		#include <logdepthbuf_pars_vertex>
		varying vec3 vNormal;
		varying vec3 vWorldPos;
		varying vec2 vUv;
		void main() {
			vUv = uv;
			vNormal = normalize((modelMatrix * vec4(normal, 0.0)).xyz);
			vec4 world = modelMatrix * vec4(position, 1.0);
			vWorldPos = world.xyz;
			gl_Position = projectionMatrix * viewMatrix * world;
			#include <logdepthbuf_vertex>
		}
	`;

	const surfaceFragment = /* glsl */ `
		#include <common>
		#include <logdepthbuf_pars_fragment>
		uniform sampler2D dayMap;
		uniform vec3 sunDir;
		varying vec3 vNormal;
		varying vec3 vWorldPos;
		varying vec2 vUv;
		void main() {
			#include <logdepthbuf_fragment>
			vec3 n = normalize(vNormal);
			vec3 v = normalize(cameraPosition - vWorldPos);
			float ndl = dot(n, sunDir);

			// Soft terminator, slightly wider than civil twilight so it reads on screen.
			float day = smoothstep(-0.1, 0.12, ndl);
			vec3 albedo = texture2D(dayMap, vUv).rgb;

			// Lambert on the day side, a faint blue-grey night side so the globe stays visible.
			// Sunlight reddens near the terminator (long path through the atmosphere): tint, don't add.
			vec3 reddening = mix(vec3(1.0, 0.72, 0.5), vec3(1.0), smoothstep(0.0, 0.3, ndl));
			// Flattened Lambert (cos^0.5) keeps most of the day side bright, as in real imagery.
			vec3 lit = albedo * reddening * (0.12 + 1.25 * pow(max(ndl, 0.0), 0.5));
			vec3 night = albedo * vec3(0.03, 0.035, 0.06);
			vec3 color = mix(night, lit, day);


			// Sun glint on water (dark, bluish pixels) and a thin bluish haze towards the limb.
			float water = smoothstep(0.12, 0.0, albedo.r - albedo.b * 0.6);
			vec3 h = normalize(sunDir + v);
			color += vec3(1.0, 0.95, 0.85) * pow(max(dot(n, h), 0.0), 60.0) * 0.6 * water * day;
			float rim = pow(1.0 - max(dot(n, v), 0.0), 3.0);
			color = mix(color, vec3(0.35, 0.6, 1.0), rim * 0.35 * day);

			gl_FragColor = vec4(color, 1.0);
			#include <tonemapping_fragment>
			#include <colorspace_fragment>
		}
	`;

	const atmosphereFragment = /* glsl */ `
		#include <common>
		#include <logdepthbuf_pars_fragment>
		uniform vec3 sunDir;
		varying vec3 vNormal;
		varying vec3 vWorldPos;
		// sqrt(1 - (1 / SHELL)^2) for SHELL = 1.04
		const float EDGE = 0.2747;
		void main() {
			#include <logdepthbuf_fragment>
			vec3 n = normalize(vNormal);
			vec3 v = normalize(cameraPosition - vWorldPos);
			// Back faces of the shell. Along the silhouette, -dot(n, v) runs from 0 at the shell's
			// outer edge to EDGE where the line of sight grazes the planet: brightest near the surface.
			float limb = pow(clamp(-dot(n, v) / EDGE, 0.0, 1.0), 1.6);
			float day = smoothstep(-0.25, 0.35, dot(n, sunDir));
			vec3 glow = mix(vec3(0.25, 0.5, 1.0), vec3(1.0, 0.55, 0.3), 0.15 * (1.0 - day));
			gl_FragColor = vec4(glow, 1.0) * limb * (0.12 + 0.88 * day);
			#include <tonemapping_fragment>
			#include <colorspace_fragment>
		}
	`;
</script>

{#if textureUrl}
	{#await useTexture(textureUrl, {
		transform: (t) => {
			t.colorSpace = SRGBColorSpace;
			t.anisotropy = 8;
			return t;
		}
	}) then texture}
		<T.Mesh>
			<T.SphereGeometry args={[meanRadius, 128, 128]} />
			<T.ShaderMaterial
				vertexShader={vertex}
				fragmentShader={surfaceFragment}
				uniforms={{ dayMap: { value: texture }, sunDir: sun }}
			/>
		</T.Mesh>
	{/await}
{:else}
	<T.Mesh>
		<T.SphereGeometry args={[meanRadius, 64, 64]} />
		<T.MeshStandardMaterial color="#4488ff" />
	</T.Mesh>
{/if}

{#if atmosphere}
	<!-- Shell at 1.04 R (exaggerated for visibility), rendered from the inside. -->
	<T.Mesh>
		<T.SphereGeometry args={[meanRadius * 1.04, 96, 96]} />
		<T.ShaderMaterial
			vertexShader={vertex}
			fragmentShader={atmosphereFragment}
			uniforms={{ sunDir: sun }}
			side={BackSide}
			transparent
			depthWrite={false}
			blending={AdditiveBlending}
		/>
	</T.Mesh>
{/if}
