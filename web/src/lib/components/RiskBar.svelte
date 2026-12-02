<script lang="ts">
  // Width proportional to R; each segment is its weighted contribution (I, P, B, A).
  // Grey levels only; status colours mark the 40/60/80 thresholds on the scale.
  let { risk, width = 120, tall = false }: { risk: any; width?: number; tall?: boolean } = $props();
  const w = $derived((risk?.weights ?? [0.3, 0.25, 0.25, 0.2]) as number[]);
  const segs = $derived([
    { k: 'I', v: (risk?.identity ?? 0) * w[0], c: 'var(--risk-i)' },
    { k: 'P', v: (risk?.device ?? 0) * w[1], c: 'var(--risk-p)' },
    { k: 'B', v: (risk?.behavior ?? 0) * w[2], c: 'var(--risk-b)' },
    { k: 'A', v: (risk?.threat ?? 0) * w[3], c: 'var(--risk-a)' }
  ]);
  const h = $derived(tall ? 20 : 8);
  const H = $derived(h + 6);
  const px = (v: number) => (v / 100) * width;
  const title = $derived(
    `R ${risk?.r} = 0,30 x I ${risk?.identity} + 0,25 x P ${risk?.device} + 0,25 x B ${risk?.behavior} + 0,20 x A ${risk?.threat}`
  );
</script>

<svg {width} height={H} role="img" aria-label={title}>
  <title>{title}</title>
  <rect x="0.5" y="3.5" width={width - 1} height={h} fill="none" stroke="var(--k-line)" />
  {#each segs as s, i (s.k)}
    {@const x = px(segs.slice(0, i).reduce((a, b) => a + b.v, 0))}
    {#if s.v > 0}
      <rect {x} y="3" width={Math.max(px(s.v), 1)} height={h + 1} fill={s.c} />
      {#if tall && px(s.v) >= 14}
        <text x={x + px(s.v) / 2} y={3 + h / 2 + 4.5} text-anchor="middle" class="seg">{s.k}</text>
      {/if}
    {/if}
  {/each}
  <line x1={px(40)} x2={px(40)} y1="0" y2={H} stroke="var(--s-stepup)" stroke-width="1.5" />
  <line x1={px(60)} x2={px(60)} y1="0" y2={H} stroke="var(--s-baca)" stroke-width="1.5" />
  <line x1={px(80)} x2={px(80)} y1="0" y2={H} stroke="var(--s-tolak)" stroke-width="1.5" />
</svg>

<style>
  .seg {
    font-family: var(--font-mono);
    font-size: var(--t-meta);
    font-weight: var(--w-strong);
    fill: var(--k-bg);
  }
</style>
