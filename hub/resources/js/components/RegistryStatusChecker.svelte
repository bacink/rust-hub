<script lang="ts">
  import { page, useForm } from '@inertiajs/svelte';
  import { BkBadge, BkButton, BkField, BkIcon, BkInput, BkSelect } from '@bkpsdm/ui-kit-svelte';
  import { getStatusPresentation, type RegistryLookupResult } from '../types/hub';

  const form = useForm({
    kind: 'integration',
    code: '',
  });

  const lookupResult = $derived(
    ($page.flash as { lookup_result?: RegistryLookupResult } | undefined)?.lookup_result ?? null,
  );

  function submitLookup(event: SubmitEvent) {
    event.preventDefault();
    $form.post('/cek-status', {
      preserveScroll: true,
    });
  }
</script>

<section class="bk-hub-panel" aria-labelledby="checker-title">
  <div class="bk-hub-section-head" style="margin-bottom: 12px;">
    <div>
      <h2 id="checker-title" class="bk-hub-section-title">Verifikasi Kode Registri</h2>
      <p class="bk-hub-section-sub">
        Periksa status operasional aplikasi atau integrasi berdasarkan kode uniknya tanpa login.
      </p>
    </div>
  </div>

  <form onsubmit={submitLookup} novalidate>
    <BkField
      label="Jenis Entri"
      forId="lookup-kind"
      error={$form.errors.kind}
      required
      class="bk-mb-4"
    >
      <BkSelect
        id="lookup-kind"
        bind:value={$form.kind}
        invalid={Boolean($form.errors.kind)}
        options={[
          { value: 'integration', label: 'Integrasi Layanan (mis. sim-asn, si-asn)' },
          { value: 'application', label: 'Aplikasi Pengguna HUB (mis. corpu)' },
        ]}
        onchange={() => {
          $form.clearErrors('kind');
        }}
      />
    </BkField>

    <BkField
      label="Kode Registri"
      forId="lookup-code"
      error={$form.errors.code}
      hint="Huruf, angka, tanda hubung (-), atau garis bawah (_)."
      required
      class="bk-mb-4"
    >
      <BkInput
        id="lookup-code"
        bind:value={$form.code}
        placeholder={$form.kind === 'application' ? 'contoh: corpu' : 'contoh: sim-asn'}
        invalid={Boolean($form.errors.code)}
        autocomplete="off"
        oninput={() => {
          $form.clearErrors('code');
        }}
      />
    </BkField>

    <BkButton
      type="primary"
      nativeType="submit"
      icon="search"
      loading={$form.processing}
      block
    >
      {$form.processing ? 'Memeriksa Registri…' : 'Periksa Status Kode'}
    </BkButton>
  </form>

  {#if lookupResult}
    {@const badge = getStatusPresentation(lookupResult.status)}
    <div class="bk-hub-lookup-result" role="status">
      <div class="bk-hub-entry-top">
        <div class="bk-hub-entry-title-wrap">
          <div class="bk-fs-xs bk-fw-700" style="color: var(--bk-primary); text-transform: uppercase; letter-spacing: 0.04em;">
            {lookupResult.kind === 'application' ? 'Aplikasi Terdaftar' : 'Integrasi Terdaftar'}
          </div>
          <div class="bk-fw-700 bk-truncate" style="margin-top: 2px;">
            {lookupResult.name}
          </div>
        </div>
        <BkBadge type={badge.badgeType} soft={badge.soft} dot>
          {badge.label}
        </BkBadge>
      </div>

      <div class="bk-hub-entry-meta" style="margin-top: 8px;">
        <span class="bk-hub-code-chip">{lookupResult.code}</span>
        <span>{lookupResult.meta_primary}</span>
      </div>
      <div class="bk-fs-xs bk-text-2" style="margin-top: 6px;">
        <BkIcon name="info" /> {lookupResult.meta_secondary}
      </div>
      {#if lookupResult.description}
        <p class="bk-fs-xs bk-text-2 bk-hub-clamp-2" style="margin: 6px 0 0;">
          {lookupResult.description}
        </p>
      {/if}
    </div>
  {/if}
</section>
