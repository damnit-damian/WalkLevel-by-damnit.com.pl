<script lang="ts" module>
  // Segoe Fluent Icons code points (fallback: Segoe MDL2 Assets, same code points), docs/design.md 12.
  export const ICONS = {
    settings: '', back: '', refresh: '', bluetooth: '', log: '',
    folder: '', 'folder-open': '', report: '', keyboard: '', eye: '',
    walk: '', download: '', chart: '', people: '', pad: '', training: '',
    down: '', right: '', check: '', edit: '', add: '', minus: '',
    file: '', shuffle: '', 'checkbox-checked': '', 'checkbox-empty': '', 'checkbox-partial': '',
    account: '', star: '', appearance: '', data: '', help: '', treadmill: '',
    close: '', up: '', 'collapse-panel': '', warning: '', 'expand-panel': '',
    language: '',
  } as const;
  export type IconName = keyof typeof ICONS;
</script>

<script lang="ts">
  interface Props {
    /** A name from ICONS, or `glyph`: a single icon font glyph (e.g. a profile icon from IconRef.glyph). */
    name?: IconName;
    glyph?: string;
    size?: number;
    /** Screen reader name; without it the icon is decoration (aria-hidden). */
    label?: string;
  }
  let { name, glyph, size = 16, label }: Props = $props();
  const char = $derived(glyph ?? (name ? ICONS[name] : ''));
</script>

<span
  class="icon-glyph"
  style:font-size="{size}px"
  role={label ? 'img' : undefined}
  aria-label={label}
  aria-hidden={label ? undefined : 'true'}>{char}</span>

<style>
  .icon-glyph {
    display: inline-grid;
    place-items: center;
    width: 1em;
    height: 1em;
    flex: none;
    font-family: var(--font-icon);
    font-style: normal;
    font-weight: normal;
    line-height: 1;
    user-select: none;
  }
</style>
