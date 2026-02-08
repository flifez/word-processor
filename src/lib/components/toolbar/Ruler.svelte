<script lang="ts">
  import { documentStore } from '$lib/stores/document.svelte';

  let editor = $derived(documentStore.editor);

  // Page dimensions (matching Editor.svelte)
  const PAGE_WIDTH = 816;
  const PAGE_PADDING = 96; // 1in = 2.54cm margins
  const CONTENT_WIDTH = PAGE_WIDTH - PAGE_PADDING * 2; // 624px

  // Metric conversion at 96dpi
  const CM_PX = 96 / 2.54; // ~37.795px per cm
  const MM_PX = CM_PX / 10; // ~3.78px per mm

  // Current paragraph attributes (transactionVersion dependency forces re-read on every editor transaction)
  let _v = $derived(documentStore.transactionVersion);
  let indent = $derived((_v, editor?.getAttributes('paragraph')?.indent ?? 0));
  let hangingIndent = $derived((_v, editor?.getAttributes('paragraph')?.hangingIndent ?? 0));

  // Marker positions in px relative to the content area start
  // indent is already in px (no level multiplication needed)
  let leftMarginPx = $derived(indent);
  let firstLinePx = $derived(leftMarginPx + hangingIndent);

  // Dragging state
  let dragging = $state<'left' | 'firstLine' | null>(null);
  let rulerEl = $state<HTMLElement>(null!);

  const RULER_HEIGHT = 22;

  function getContentX(clientX: number): number {
    if (!rulerEl) return 0;
    const rect = rulerEl.getBoundingClientRect();
    const zoom = documentStore.zoom / 100;
    const rulerContentLeft = rect.left + PAGE_PADDING * zoom;
    return Math.max(0, Math.min(CONTENT_WIDTH, (clientX - rulerContentLeft) / zoom));
  }

  function snapToGrid(px: number, gridSize: number): number {
    return Math.round(px / gridSize) * gridSize;
  }

  function onMarkerDown(type: 'left' | 'firstLine', event: MouseEvent) {
    event.preventDefault();
    dragging = type;

    const onMove = (e: MouseEvent) => {
      const x = getContentX(e.clientX);

      if (dragging === 'left') {
        const snapped = snapToGrid(x, CM_PX);
        editor?.chain().focus().setIndent(Math.round(snapped)).run();
      } else if (dragging === 'firstLine') {
        const currentLeftMargin = editor?.getAttributes('paragraph')?.indent ?? 0;
        const offset = snapToGrid(x - currentLeftMargin, MM_PX);
        const clamped = Math.max(-currentLeftMargin, Math.min(CONTENT_WIDTH - currentLeftMargin, offset));
        editor?.chain().focus().setHangingIndent(Math.round(clamped)).run();
      }
    };

    const onUp = () => {
      dragging = null;
      window.removeEventListener('mousemove', onMove);
      window.removeEventListener('mouseup', onUp);
    };

    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
  }

  // Generate cm/mm tick marks across the content area
  const totalMm = Math.floor(CONTENT_WIDTH / MM_PX);
  const ticks: { x: number; height: number; label?: string }[] = [];
  for (let mm = 0; mm <= totalMm; mm++) {
    const x = mm * MM_PX;
    if (x > CONTENT_WIDTH + 0.5) break;
    if (mm % 10 === 0) {
      const cm = mm / 10;
      ticks.push({ x, height: 10, label: cm > 0 ? String(cm) : undefined });
    } else if (mm % 5 === 0) {
      ticks.push({ x, height: 6 });
    } else {
      ticks.push({ x, height: 3 });
    }
  }
</script>

<div class="ruler-container">
  <div
    class="ruler"
    bind:this={rulerEl}
    style="transform: scale({documentStore.zoom / 100}); transform-origin: top center;"
  >
    <!-- Margin shading -->
    <div class="margin-shade left-margin" style="width: {PAGE_PADDING}px"></div>
    <div class="margin-shade right-margin" style="width: {PAGE_PADDING}px; left: {PAGE_WIDTH - PAGE_PADDING}px"></div>

    <!-- Tick marks -->
    <svg class="ruler-ticks" width={PAGE_WIDTH} height={RULER_HEIGHT}>
      {#each ticks as tick}
        <line
          x1={PAGE_PADDING + tick.x}
          y1={RULER_HEIGHT}
          x2={PAGE_PADDING + tick.x}
          y2={RULER_HEIGHT - tick.height}
          stroke="#999"
          stroke-width="0.75"
        />
        {#if tick.label}
          <text
            x={PAGE_PADDING + tick.x}
            y={8}
            text-anchor="middle"
            fill="#666"
            font-size="8"
            font-family="system-ui, sans-serif"
          >{tick.label}</text>
        {/if}
      {/each}
    </svg>

    <!-- First-line indent marker (top, down-pointing triangle) -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="marker first-line-marker"
      class:active={dragging === 'firstLine'}
      style="left: {PAGE_PADDING + firstLinePx}px"
      onmousedown={(e) => onMarkerDown('firstLine', e)}
      title="First line indent"
    >
      <svg width="10" height="6" viewBox="0 0 10 6">
        <polygon points="0,0 10,0 5,6" fill={dragging === 'firstLine' ? '#1a73e8' : '#555'} />
      </svg>
    </div>
    <!-- Left indent marker (bottom baseline, up-pointing triangle) -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="marker left-margin-marker"
      class:active={dragging === 'left'}
      style="left: {PAGE_PADDING + leftMarginPx}px"
      onmousedown={(e) => onMarkerDown('left', e)}
      title="Left indent"
    >
      <svg width="10" height="6" viewBox="0 0 10 6">
        <polygon points="0,6 10,6 5,0" fill={dragging === 'left' ? '#1a73e8' : '#555'} />
      </svg>
    </div>
  </div>
</div>

<style>
  .ruler-container {
    background: #e8e8e8;
    border-bottom: 1px solid #ccc;
    overflow: visible;
    display: flex;
    justify-content: center;
  }

  .ruler {
    position: relative;
    width: 816px;
    height: 22px;
    background: #f0f0f0;
    user-select: none;
  }

  .margin-shade {
    position: absolute;
    top: 0;
    height: 100%;
    background: #d8d8d8;
  }

  .left-margin {
    left: 0;
  }

  .ruler-ticks {
    position: absolute;
    top: 0;
    left: 0;
  }

  .marker {
    position: absolute;
    cursor: ew-resize;
    z-index: 1;
    transform: translateX(-5px);
    line-height: 0;
  }

  .marker:hover svg polygon,
  .marker.active svg polygon {
    fill: #1a73e8;
  }

  .first-line-marker {
    top: 0;
  }

  .left-margin-marker {
    top: 16px; /* 22px ruler - 6px marker */
  }
</style>
