<script lang="ts">
  import { Link, router } from '@inertiajs/svelte';
  import { BkBadge, BkButton, BkEmpty, BkIcon, BkInput, BkSelect, BkSkeleton } from '@bkpsdm/ui-kit-svelte';
  import ServiceCoverageTable from '../../components/ServiceCoverageTable.svelte';
  import {
    formatNumberId,
    getAuthTypeLabel,
    getStatusPresentation,
    type CatalogFilters,
    type HubOverviewMetrics,
    type PublicIntegrationSummary,
    type ServiceCoverageRow,
  } from '../../types/hub';

  interface Props {
    overview: HubOverviewMetrics;
    service_matrix: ServiceCoverageRow[];
    integrations: PublicIntegrationSummary[];
    filters: CatalogFilters;
    checked_at: string;
  }

  let { overview, service_matrix = [], integrations = [], filters, checked_at }: Props = $props();

  let searchQuery = $state('');
  let statusFilter = $state('');
  let adapterFilter = $state('');
  let loading = $state(false);

  $effect(() => {
    searchQuery = filters?.q ?? '';
    statusFilter = filters?.status ?? '';
    adapterFilter = filters?.adapter ?? '';
  });

  const hasFilter = $derived(
    Boolean(searchQuery.trim() || statusFilter.trim() || adapterFilter.trim()),
  );

  function applyFilter(overrides: Partial<CatalogFilters> = {}) {
    const q = overrides.q ?? searchQuery;
    const status = overrides.status ?? statusFilter;
    const adapter = overrides.adapter ?? adapterFilter;
    const params: Record<string, string> = {};
    if (q.trim()) params.q = q.trim();
    if (status.trim()) params.status = status.trim();
    if (adapter.trim()) params.adapter = adapter.trim();

    loading = true;
    router.get('/integrasi', params, {
      only: ['integrations', 'filters', 'checked_at'],
      preserveState: true,
      preserveScroll: true,
      replace: true,
      onFinish: () => {
        loading = false;
      },
    });
  }

  function resetFilter() {
    searchQuery = '';
    statusFilter = '';
    adapterFilter = '';
    applyFilter({ q: '', status: '', adapter: '' });
  }
</script>

<svelte:head>
  <title>Integrasi Layanan</title>
</svelte:head>

<section class="bk-hub-section">
  <div class="bk-hub-section-head">
    <div>
      <div class="bk-hub-eyebrow">
        <BkIcon name="activity" />
        <span>Katalog Konektor HUB</span>
      </div>
      <h1 class="bk-hub-h1" style="font-size: clamp(24px, 3vw, 32px);">
        Integrasi Layanan Eksternal
      </h1>
      <p class="bk-hub-lead">
        Total <span class="bk-hub-mono bk-fw-700">{formatNumberId(overview.integrations.total)}</span>
        integrasi terdaftar pada <span class="bk-hub-mono bk-fw-700">{formatNumberId(overview.adapters.total)}</span>
        adapter (<span class="bk-hub-mono">{formatNumberId(overview.integrations.active)}</span> aktif) &middot;
        Pembaruan <span class="bk-hub-mono">{checked_at}</span>.
      </p>
    </div>

    <div class="bk-flex bk-gap-2" style="flex-wrap: wrap;">
      <Link href="/" class="bk-btn bk-btn-outline bk-btn-sm">
        <BkIcon name="home" />
        <span>Kembali ke Ringkasan</span>
      </Link>
      <Link href="/masuk" class="bk-btn bk-btn-primary bk-btn-sm">
        <BkIcon name="lock" />
        <span>Kelola via SSO</span>
      </Link>
    </div>
  </div>
</section>

<section class="bk-hub-section">
  <ServiceCoverageTable
    rows={service_matrix}
    selectedAdapter={adapterFilter}
    onSelectAdapter={(key) => {
      adapterFilter = key;
      applyFilter({ adapter: key });
    }}
  />
</section>

<section class="bk-hub-section bk-hub-panel">
  <form
    class="bk-hub-filter-row"
    style="margin-bottom: 14px;"
    onsubmit={(e) => {
      e.preventDefault();
      applyFilter();
    }}
  >
    <BkInput
      bind:value={searchQuery}
      icon="search"
      size="sm"
      placeholder="Cari kode, nama integrasi, atau kategori…"
      aria-label="Cari integrasi"
    />
    <BkSelect
      bind:value={statusFilter}
      size="sm"
      options={[
        { value: '', label: 'Semua status' },
        { value: 'active', label: 'Aktif' },
        { value: 'testing', label: 'Uji Coba' },
        { value: 'draft', label: 'Draf' },
        { value: 'disabled', label: 'Nonaktif' },
      ]}
      onchange={() => applyFilter({ status: statusFilter })}
    />
    <div class="bk-hub-filter-actions">
      <BkSelect
        bind:value={adapterFilter}
        size="sm"
        options={[
          { value: '', label: 'Semua adapter' },
          ...service_matrix.map((r) => ({ value: r.adapter_key, label: r.adapter_name })),
        ]}
        onchange={() => applyFilter({ adapter: adapterFilter })}
      />
      <BkButton type="outline" size="sm" nativeType="submit" {loading}>Cari</BkButton>
      {#if hasFilter}
        <BkButton type="ghost" size="sm" onclick={resetFilter}>Reset</BkButton>
      {/if}
    </div>
  </form>

  {#if loading}
    <BkSkeleton variant="title" width="40%" class="bk-mb-2" />
    <BkSkeleton variant="text" width="100%" class="bk-mb-2" />
    <BkSkeleton variant="text" width="82%" />
  {:else if integrations.length === 0}
    <BkEmpty
      icon="activity"
      title={hasFilter ? 'Integrasi tidak ditemukan' : 'Belum ada integrasi terkonfigurasi'}
      text={hasFilter
        ? 'Tidak ada integrasi yang memenuhi kriteria pencarian atau filter saat ini.'
        : 'Admin HUB belum mendaftarkan koneksi ke layanan eksternal di lingkungan ini.'}
    >
      {#if hasFilter}
        <BkButton type="outline" size="sm" onclick={resetFilter}>Reset Filter</BkButton>
      {:else}
        <Link href="/masuk" class="bk-btn bk-btn-primary bk-btn-sm">Masuk Portal Admin</Link>
      {/if}
    </BkEmpty>
  {:else}
    <div class="bk-hub-entry-list">
      {#each integrations as item (item.code + ':' + item.ownership_label)}
        {@const badge = getStatusPresentation(item.status)}
        <article class="bk-hub-entry-row">
          <div class="bk-hub-entry-top">
            <div class="bk-hub-entry-title-wrap">
              <h2 class="bk-hub-entry-title bk-truncate">{item.name}</h2>
              <div class="bk-hub-entry-meta" style="margin-top: 4px;">
                <span class="bk-hub-code-chip">{item.code}</span>
                <span>{item.adapter_name}</span>
              </div>
            </div>
            <BkBadge type={badge.badgeType} soft={badge.soft} dot>{badge.label}</BkBadge>
          </div>
          <div class="bk-hub-entry-meta">
            <span>Kepemilikan: <strong>{item.ownership_label}</strong></span>
            <span>Auth: <span class="bk-hub-mono">{getAuthTypeLabel(item.auth_type)}</span></span>
            <span>Endpoint: <span class="bk-hub-mono">{formatNumberId(item.endpoint_count)}</span></span>
            <span>Kategori: <span class="bk-hub-mono">{item.category}</span></span>
          </div>
        </article>
      {/each}
    </div>
  {/if}
</section>
