<script lang="ts">
  // Treadmill connection status card (docs/design.md 8.14, docs/texts.md 3): fixed height 62,
  // a status dot (neutral, "searching" pulses), title and subtitle on one line each, an action
  // button as wide as the longest possible label, so a status change moves nothing.
  // The core builds the texts (device.status, contract 9.1) from the main.status.* keys.
  import Button from '../../lib/ui/button.svelte';
  import * as api from '../../lib/api';
  import { core, attempt } from '../../lib/state.svelte';
  import { t } from '../../lib/texts';

  const status = $derived(core.device.status);
  const LABELS = [
    ...new Set([
      t('main.status.none.action'),
      t('main.status.disconnected.action'),
      t('main.status.scanning.action'),
      t('main.status.connected.action'),
      t('main.status.retrying.action'),
      t('main.status.bt-off.action'),
      t('main.status.unsupported.action'),
      t('main.status.simulator.action'),
    ]),
  ];
  const dot = $derived(
    status.tone === 'danger' ? 'error' : status.tone === 'run' ? 'warn' : status.busy ? 'busy' : status.tone === 'muted' ? 'none' : 'ok',
  );
  // a label outside the list (another text from the core) has to fit too
  const labels = $derived(LABELS.includes(status.actionLabel) ? LABELS : [...LABELS, status.actionLabel]);
</script>

<section class="container"><div class="status">
  <span class="dot {dot}" class:pulsing={status.busy} aria-hidden="true"></span>
  <span class="texts" aria-live="polite">
    <span class="title one-line" title={status.title}>{status.title}</span>
    <span class="subtitle one-line" title={status.sub}>{status.sub}</span>
  </span>
  <Button
    variant={status.primary ? 'primary' : 'plain'}
    text={status.actionLabel}
    texts={labels}
    onclick={() => attempt(api.deviceStatusAction())}
  />
</div></section>

<style>
  .container {
    container-type: inline-size;
    min-width: 0;
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--surface);
    contain: layout paint;
  }
  .status {
    display: grid;
    grid-template-columns: 10px minmax(0, 1fr) auto;
    align-items: center;
    gap: 10px;
    height: 60px;
    padding: 0 8px 0 14px;
  }
  /* narrow: title and subtitle across the full width, the button under them; the height depends
     only on the window width, not on the status */
  @container (max-width: 459px) {
    .status {
      grid-template-columns: 10px minmax(0, 1fr);
      row-gap: 8px;
      height: auto;
      padding: 10px 12px 12px;
    }
    .status > :global(.button) { grid-column: 1 / -1; width: 100%; }
  }
  .dot {
    width: 10px;
    height: 10px;
    border-radius: var(--r-round);
    background: var(--status-ok);
  }
  .busy,
  .none { background: var(--status-busy); }
  .warn { background: var(--status-warn); }
  .error { background: var(--status-error); }
  .pulsing { animation: wl-pulse 1000ms var(--ease-smooth) infinite; }
  .texts { display: flex; flex-direction: column; min-width: 0; }
  .title { font-size: var(--fs-base); font-weight: var(--fw-semibold); line-height: var(--lh-tight); }
  .subtitle { font-size: var(--fs-md); color: var(--text-2); line-height: var(--lh-tight); }
</style>
