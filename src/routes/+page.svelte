<script lang="ts">
	import { Presentation } from '@animotion/core';
	import initWasm from 'talk-wasm';

	import TitleSlide from '$lib/slides/TitleSlide.svelte';
	import KeplerianSlide from '$lib/slides/KeplerianSlide.svelte';
	import IntroSlide from '$lib/slides/IntroSlide.svelte';
	import LifecycleSlide from '$lib/slides/LifecycleSlide.svelte';
	import EsocSlide from '$lib/slides/EsocSlide.svelte';
	import TradeOffSlide from '$lib/slides/TradeOffSlide.svelte';
	import EphemeristaSlide from '$lib/slides/EphemeristaSlide.svelte';
	import PoliastroDeadSlide from '$lib/slides/PoliastroDeadSlide.svelte';
	import RwirSlide from '$lib/slides/RwirSlide.svelte';
	import TimeSlide from '$lib/slides/TimeSlide.svelte';
	import TypeSafeTimeSlide from '$lib/slides/TypeSafeTimeSlide.svelte';
	import OrbitSlide from '$lib/slides/OrbitSlide.svelte';
	import NyxSlide from '$lib/slides/NyxSlide.svelte';
	import NexosimDemoSlide from '$lib/slides/NexosimDemoSlide.svelte';
	import LessonsSlide from '$lib/slides/LessonsSlide.svelte';
	import LoxNameSlide from '$lib/slides/LoxNameSlide.svelte';
	import StudySlide from '$lib/slides/StudySlide.svelte';
	import GUISlide from '$lib/slides/GUISlide.svelte';
	import LsimSlide from '$lib/slides/LsimSlide.svelte';
	import ElmSlide from '$lib/slides/ElmSlide.svelte';
	import ShoppingListSlide from '$lib/slides/ShoppingListSlide.svelte';
	import ClosingSlide from '$lib/slides/ClosingSlide.svelte';

	// Initialise the Lox/NeXosim WASM module once before any slide uses it.
	await initWasm();
</script>

<Presentation
	class="bg-lox"
	options={{ history: true, transition: 'slide', controls: false, progress: true }}
>
	<!-- 1 · Hook -->
	<TitleSlide />
	<KeplerianSlide />
	<IntroSlide />
	<LoxNameSlide />

	<!-- 2 · The world we work in -->
	<LifecycleSlide />
	<EsocSlide />

	<!-- 3 · The trap -->
	<TradeOffSlide />

	<!-- 4 · The saga -->
	<StudySlide />
	<GUISlide />
	<LsimSlide />
	<ElmSlide />
	<EphemeristaSlide />
	<PoliastroDeadSlide />
	<RwirSlide />
	<ShoppingListSlide />

	<!-- 5 · Why Rust was right -->
	<TimeSlide />
	<TypeSafeTimeSlide />
	<OrbitSlide />

	<!-- 6 · Friends -->
	<NyxSlide />

	<!-- 7 · Finale -->
	<NexosimDemoSlide />

	<!-- 8 · Send-off -->
	<LessonsSlide />
	<ClosingSlide />
</Presentation>
