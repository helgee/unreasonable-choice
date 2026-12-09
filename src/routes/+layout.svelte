<script lang="ts">
	import '../styles/app.css';

	let { children } = $props();
</script>

<svelte:head>
	<title>The Unreasonable Choice</title>
</svelte:head>

{@render children()}
