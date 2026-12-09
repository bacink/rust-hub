<script lang="ts">
  import { Link, router } from '@inertiajs/svelte';
  import {
    BkBadge,
    BkButton,
    BkEmpty,
    BkIcon,
    BkInput,
    BkSelect,
    BkSkeleton,
  } from '@bkpsdm/ui-kit-svelte';
  import {
    formatNumberId,
    getAuthTypeLabel,
    getStatusPresentation,
    type CatalogFilters,
    type PublicApplicationSummary,
    type PublicIntegrationSummary,
    type ServiceCoverageRow,
  } from '../types/hub';

  interface Props {
    integrations: PublicIntegrationSummary[];
    applications: PublicApplicationSummary[];
    serviceMatrix: ServiceCoverageRow[];
    filters: CatalogFilters;
    baseUrl?: string;
    onlyProps?: string[];
  }

  let {
    integrations = [],
    applications = [],
    serviceMatrix = [],
    filters,
    baseUrl = '/',
    onlyProps = ['integrations', 'applications', 'filters'],
  }: Props = $props();

  let activeTab = $state<'integrations' | 'applications'>('integrations');
  let searchQuery = $state('');
  let statusFilter = $state('');
  let adapterFilter = $state('');
  let reloading = $state(false);

  $effect(() => {
    activeTab = filters?.tab === 'applications' ? 'applications' : 'integrations';
    searchQuery = filters?.q ?? '';
    statusFilter = filters?.status ?? '';
    adapterFilter = filters?.adapter ?? '';
  });

  const hasActiveFilter = $derived(
    Boolean(searchQuery.trim() || statusFilter.trim() || adapterFilter.trim()),
  );

  const statusOptions = $derived(
    activeTab === 'integrations'
      ? [
          { value: '', label: 'Semua status' },
          { value: 'active', label: 'Aktif' },
          { value: 'testing', label: 'Uji Coba' },
          { value: 'draft', label: 'Draf' },
          { value: 'disabled', label: 'Nonaktif' },
        ]
      : [
          { value: '', label: 'Semua status' },
          { value: 'active', label: 'Aktif' },
          { value: 'suspended', label: 'Ditangguhkan' },
          { value: 'archived', label: 'Diarsipkan' },
        ],
  );

  const adapterOptions = $derived([
    { value: '', label: 'Semua adapter' },
    ...serviceMatrix.map((row) => ({
      value: row.adapter_key,
      label: row.adapter_name,
    })),
  ]);

  function applyFilters(overrides: Partial<CatalogFilters> = {}) {
    const nextTab = overrides.tab ?? activeTab;
    const nextQ = overrides.q ?? searchQuery;
    const nextStatus = overrides.status ?? statusFilter;
    const nextAdapter = nextTab === 'integrations' ? (overrides.adapter ?? adapterFilter) : '';

    const params: Record<string, string> = {};
    if (nextTab !== 'integrations') params.tab = nextTab;
    if (nextQ.trim()) params.q = nextQ.trim();
    if (nextStatus.trim()) params.status = nextStatus.trim();
    if (nextAdapter.trim()) params.adapter = nextAdapter.trim();

    reloading = true;
    router.get(baseUrl, params, {
      only: onlyProps,
      preserveState: true,
      preserveScroll: true,
      replace: true,
      onFinish: () => {
        reloading = false;
      },
    });
  }

  function handleTabChange(nextTab: 'integrations' | 'applications') {
    if (activeTab === nextTab) return;
    activeTab = nextTab;
    statusFilter = '';
    if (nextTab === 'applications') adapterFilter = '';
    applyFilters({ tab: nextTab, status: '', adapter: '' });
  }

  function resetFilters() {
    searchQuery = '';
    statusFilter = '';
    adapterFilter = '';
    applyFilters({ q: '', status: '', adapter: '' });
  }

  function handleFormSubmit(event: SubmitEvent) {
    event.preventDefault();
    applyFilters();
  }
</script>

<section class="bk-hub-panel" aria-label="Direktori registri HUB">
  <div class="bk-hub-toolbar">
    <div class="bk-hub-tab-strip" role="tablist" aria-label="Kategori registri">
      <button
        type="button"
        role="tab"
        aria-selected={activeTab === 'integrations'}
        class={['bk-hub-tab-btn', activeTab === 'integrations' ? 'is-active' : ''].join(' ')}
        onclick={() => handleTabChange('integrations')}
      >
        <BkIcon name="activity" />
        <span>Integrasi Layanan</span>
        <span class="bk-hub-mono">({formatNumberId(integrations.length)})</span>
      </button>

      <button
        type="button"
        role="tab"
        aria-selected={activeTab === 'applications'}
        class={['bk-hub-tab-btn', activeTab === 'applications' ? 'is-active' : ''].join(' ')}
        onclick={() => handleTabChange('applications')}
      >
        <BkIcon name="grid" />
        <span>Aplikasi Pengguna HUB</span>
        <span class="bk-hub-mono">({formatNumberId(applications.length)})</span>
      </button>
    </div>

    <form class="bk-hub-filter-row" onsubmit={handleFormSubmit}>
      <BkInput
        bind:value={searchQuery}
        icon="search"
        size="sm"
        placeholder={activeTab === 'integrations'
          ? 'Cari kode, nama integrasi, atau kategori…'
          : 'Cari kode aplikasi, nama, atau OPD pemilik…'}
        aria-label="Kata kunci pencarian"
      />

      <BkSelect
        bind:value={statusFilter}
        size="sm"
        options={statusOptions}
        aria-label="Filter status"
        onchange={() => applyFilters({ status: statusFilter })}
      />

      <div class="bk-hub-filter-actions">
        {#if activeTab === 'integrations' && serviceMatrix.length > 0}
          <BkSelect
            bind:value={adapterFilter}
            size="sm"
            options={adapterOptions}
            aria-label="Filter adapter layanan"
            onchange={() => applyFilters({ adapter: adapterFilter })}
          />
        {/if}

        <BkButton type="outline" size="sm" nativeType="submit" loading={reloading}>
          Cari
        </BkButton>

        {#if hasActiveFilter}
          <BkButton type="ghost" size="sm" onclick={resetFilters}>
            Reset
          </BkButton>
        {/if}
      </div>
    </form>
  </div>

  {#if reloading}
    <div style="display: flex; flex-direction: column; gap: 10px;">
      <BkSkeleton variant="title" width="48%" />
      <BkSkeleton variant="text" width="100%" />
      <BkSkeleton variant="text" width="88%" />
      <BkSkeleton variant="text" width="70%" />
    </div>
  {:else if activeTab === 'integrations'}
    {#if integrations.length === 0}
      <BkEmpty
        icon="activity"
        title={hasActiveFilter
          ? 'Tidak ada integrasi yang cocok dengan filter'
          : 'Belum ada integrasi layanan terdaftar'}
        text={hasActiveFilter
          ? 'Ubah kata kunci pencarian atau hapus filter status dan adapter yang aktif.'
          : 'Integrasi ke SIM-ASN, SI-ASN, TTE, atau layanan REST lain akan tampil di sini setelah didaftarkan admin HUB.'}
      >
        <div class="bk-flex bk-gap-2" style="justify-content: center; flex-wrap: wrap;">
          {#if hasActiveFilter}
            <BkButton type="outline" size="sm" onclick={resetFilters}>
              Reset Filter
            </BkButton>
          {/if}
          <Link href="/masuk" class="bk-btn bk-btn-primary bk-btn-sm">
            Masuk Portal Admin
          </Link>
        </div>
      </BkEmpty>
    {:else}
      <div class="bk-hub-entry-list">
        {#each integrations as item (item.code + ':' + item.ownership_label)}
          {@const badge = getStatusPresentation(item.status)}
          <article class="bk-hub-entry-row">
            <div class="bk-hub-entry-top">
              <div class="bk-hub-entry-title-wrap">
                <h3 class="bk-hub-entry-title bk-truncate">{item.name}</h3>
                <div class="bk-hub-entry-meta" style="margin-top: 4px;">
                  <span class="bk-hub-code-chip">{item.code}</span>
                  <span>{item.adapter_name}</span>
                </div>
              </div>
              <BkBadge type={badge.badgeType} soft={badge.soft} dot>
                {badge.label}
              </BkBadge>
            </div>
            <div class="bk-hub-entry-meta">
              <span>
                Kepemilikan: <strong>{item.ownership_label}</strong>
              </span>
              <span>
                Autentikasi: <span class="bk-hub-mono">{getAuthTypeLabel(item.auth_type)}</span>
              </span>
              <span>
                Endpoint: <span class="bk-hub-mono">{formatNumberId(item.endpoint_count)}</span>
              </span>
              <span>
                Kategori: <span class="bk-hub-mono">{item.category}</span>
              </span>
            </div>
          </article>
        {/each}
      </div>
    {/if}
  {:else if applications.length === 0}
    <BkEmpty
      icon="grid"
      title={hasActiveFilter
        ? 'Tidak ada aplikasi yang cocok dengan filter'
        : 'Belum ada aplikasi konsumen terdaftar'}
      text={hasActiveFilter
        ? 'Coba kata kunci atau status lain untuk menampilkan aplikasi yang terhubung ke HUB.'
        : 'Aplikasi BKPSDM (seperti Karawang Corpu atau Mutasi & Rotasi) akan muncul di sini setelah didaftarkan oleh admin HUB.'}
    >
      <div class="bk-flex bk-gap-2" style="justify-content: center; flex-wrap: wrap;">
        {#if hasActiveFilter}
          <BkButton type="outline" size="sm" onclick={resetFilters}>
            Reset Filter
          </BkButton>
        {/if}
        <Link href="/masuk" class="bk-btn bk-btn-primary bk-btn-sm">
          Registrasi via Portal Admin
        </Link>
      </div>
    </BkEmpty>
  {:else}
    <div class="bk-hub-entry-list">
      {#each applications as app (app.code)}
        {@const badge = getStatusPresentation(app.status)}
        <article class="bk-hub-entry-row">
          <div class="bk-hub-entry-top">
            <div class="bk-hub-entry-title-wrap">
              <h3 class="bk-hub-entry-title bk-truncate">{app.name}</h3>
              <div class="bk-hub-entry-meta" style="margin-top: 4px;">
                <span class="bk-hub-code-chip">{app.code}</span>
                <span class="bk-truncate">{app.owner_unit}</span>
              </div>
            </div>
            <BkBadge type={badge.badgeType} soft={badge.soft} dot>
              {badge.label}
            </BkBadge>
          </div>
          {#if app.description}
            <p class="bk-fs-xs bk-text-2 bk-hub-clamp-2" style="margin: 0;">
              {app.description}
            </p>
          {/if}
          <div class="bk-hub-entry-meta">
            <span>
              Integrasi khusus aplikasi:
              <span class="bk-hub-mono bk-fw-700">{formatNumberId(app.integration_count)}</span>
            </span>
          </div>
        </article>
      {/each}
    </div>
  {/if}
</section>
