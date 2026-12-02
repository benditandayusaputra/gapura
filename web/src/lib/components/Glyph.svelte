<script lang="ts">
  // Candi bentar: two symmetric three-tier towers, gap = one third of a tower width.
  let { size = 20, color = 'var(--k-brand)' }: { size?: number; color?: string } = $props();
</script>

<svg width={(size * 14) / 20} height={size} viewBox="0 0 14 20" role="img" aria-label="Glyph GAPURA">
  <path fill={color} d="M0 20V12H1.5V6H3V0H6V20Z M14 20V12H12.5V6H11V0H8V20Z" />
</svg>
