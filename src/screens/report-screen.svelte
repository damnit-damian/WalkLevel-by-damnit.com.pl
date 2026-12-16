<script lang="ts">
  // Screen: Report a problem (route 'report'), docs/texts.md 18.3, contract 6.11.
  // The only accent: "Send report". A description that is too short shows an error right under the
  // field with the number of missing characters, gone once the description is long enough. The sending
  // state (report.busy/status) comes from the core; a command error (other than the description
  // check) shows in the same place in red.
  import Page from '../lib/ui/page.svelte';
  import TextField from '../lib/ui/text-field.svelte';
  import SegmentedControl from '../lib/ui/segmented-control.svelte';
  import Card from '../lib/ui/card.svelte';
  import Button from '../lib/ui/button.svelte';
  import * as api from '../lib/api';
  import { t } from '../lib/texts';
  import { core, type ScreenProps } from '../lib/state.svelte';

  let _props: ScreenProps = $props();

  let form: HTMLDivElement;
  let description = $state('');
  let contact = $state('');
  let period = $state(core.statics.reportDefaultS);
  /** After trying to send a description that is too short: the error under the field, counted live. */
  let showError = $state(false);
  /** Error message of the last command (network, disk, server). */
  let commandError = $state('');
  /** Command in progress before the core reports report.busy: a second click does not send twice. */
  let sending = $state(false);

  const minimum = $derived(core.statics.reportMinChars);
  // characters as the core counts them (code points, so an emoji is one character)
  const length = $derived([...description.trim()].length);
  /** Description error returned by the core (shown until the description changes). */
  let coreError = $state('');
  const descriptionError = $derived(
    !showError
      ? ''
      : coreError ||
          (length >= minimum
            ? ''
            : length === 0
              ? t('report.error.empty')
              : t('report.error.too-short', { liczba: minimum - length })),
  );
  const periods = $derived(core.statics.reportPeriods.map((p) => ({ value: p.seconds, label: p.label })));
  const server = $derived(core.app.reportEndpoint);
  const busy = $derived(core.report.busy || sending);
  const status = $derived(commandError || core.report.status);

  function checkDescription() {
    coreError = '';
    if (showError && length >= minimum) showError = false;
  }

  function showDescriptionError() {
    showError = true;
    form.querySelector('textarea')?.focus();
  }

  async function runCommand(send: boolean) {
    if (busy) return;
    commandError = '';
    sending = true;
    try {
      if (send) {
        await api.reportSend(description.trim(), contact.trim(), period);
        // as in 0.5.x: the description is cleared only after the server got it; with e-mail it stays
        if (server) description = '';
      } else {
        await api.reportSave(description.trim(), contact.trim(), period);
      }
    } catch (e) {
      if (!api.isCmdError(e) || e.code === 'cancelled') return;
      if (e.code === 'invalid' && send) {
        coreError = e.message;
        showDescriptionError();
      } else commandError = e.message;
    } finally {
      sending = false;
    }
  }

  function submit() {
    if (length < minimum) return showDescriptionError();
    void runCommand(true);
  }
</script>

<Page title={t('report.title')}>
  <div class="report" bind:this={form}>
    <p class="intro">{t('report.intro')}</p>

    <TextField
      type="multiline"
      label={t('report.about-label')}
      placeholder={t('report.about-example')}
      error={descriptionError}
      maxlength={5000}
      bind:value={description}
      oninput={checkDescription}
    />

    <TextField
      label={t('report.contact-label')}
      placeholder={t('report.contact-example')}
      autocomplete="off"
      maxlength={200}
      bind:value={contact}
    />

    <div class="period">
      <span class="label" aria-hidden="true">{t('report.period-label')}</span>
      <SegmentedControl options={periods} label={t('report.period-aria')} bind:value={period} />
      <p class="hint">{t('report.period-about')}</p>
    </div>

    <Card title={t('report.included-title')}>
      <ul class="list">
        <li>{t('report.included-1')}</li>
        <li>{t('report.included-2')}</li>
        <li>{t('report.included-3')}</li>
      </ul>
      <p class="sentence">{t('report.not-included')}</p>
      <p class="sentence">{server ? t('report.route-generic') : t('report.route-email')}</p>
    </Card>

    <div class="actions">
      <Button
        variant="primary"
        text={server ? t('report.send') : t('report.prepare-email')}
        disabled={busy}
        onclick={submit}
      />
      <Button
        text={t('report.save')}
        title={t('report.save-hint')}
        disabled={busy}
        onclick={() => runCommand(false)}
      />
    </div>
    <p class="status" class:error={!!commandError} class:pending={busy} role="status" aria-live="polite">{status}</p>
  </div>
</Page>

<style>
  .report {
    display: flex;
    flex-direction: column;
    gap: var(--sp-4);
    min-width: 0;
  }
  .intro { color: var(--text-2); font-size: var(--fs-md); }
  .period { display: flex; flex-direction: column; gap: 6px; min-width: 0; }
  .label { font-size: var(--fs-md); font-weight: var(--fw-semibold); }
  .hint { font-size: var(--fs-sm); color: var(--text-2); }

  .list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding-inline-start: 1.25em;
    list-style: disc;
    font-size: var(--fs-md);
  }
  .list li::marker { color: var(--text-2); }
  .sentence { font-size: var(--fs-sm); color: var(--text-2); }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sp-2);
    min-width: 0;
  }
  .actions > :global(*) { flex: 1 1 200px; }

  /* Room for two status lines is reserved, so the buttons above it do not jump */
  .status {
    min-height: calc(2 * var(--lh-body) * var(--fs-md));
    margin-top: calc(-1 * var(--sp-2));
    font-size: var(--fs-md);
    color: var(--text);
  }
  .status.pending { color: var(--text-2); }
  .status.error { color: var(--danger); }
</style>
