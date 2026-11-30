<script lang="ts">
  import { brands, icons } from './icons';

  // One icon by name: a Lucide line icon, or a brand logo (filled, one path).
  let { name, size = '58%', stroke = 2.1 }: { name: string | undefined; size?: string | number; stroke?: number } = $props();

  const brand = $derived(name ? brands[name] : undefined);
  const Icon = $derived(icons[name ?? 'square'] ?? icons.square);
</script>

{#if brand}
  <svg class="brand" viewBox="0 0 24 24" width={size} height={size} fill="currentColor" aria-hidden="true"><path d={brand.path} /></svg>
{:else}
  <Icon {size} strokeWidth={stroke} />
{/if}

<style>
  /* Logos fill their box edge to edge; line icons have some air around them. */
  .brand {
    transform: scale(0.84);
  }
</style>
