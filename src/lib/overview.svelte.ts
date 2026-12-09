/**
 * Reactive flag for reveal.js's overview mode (the `overview` class on `.reveal`).
 *
 * Threlte sizes its canvas with getBoundingClientRect(), which includes the overview's
 * scale transform, and a transform change never triggers its ResizeObserver. So 3D
 * canvases are unmounted while the overview is open and remeasured when it closes.
 */
class Overview {
	active = $state(false);

	constructor() {
		if (typeof document === 'undefined') return;
		const attach = () => {
			const root = document.querySelector('.reveal');
			if (!root) return requestAnimationFrame(attach);
			const update = () => (this.active = root.classList.contains('overview'));
			update();
			new MutationObserver(update).observe(root, { attributes: true, attributeFilter: ['class'] });
		};
		attach();
	}
}

export const overview = new Overview();
