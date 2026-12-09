<script lang="ts">
  import { Link, router } from '@inertiajs/svelte';
  import { BkBadge, BkButton, BkEmpty, BkIcon, BkInput, BkSelect, BkSkeleton } from '@bkpsdm/ui-kit-svelte';
  import {
    formatNumberId,
    getStatusPresentation,
    type CatalogFilters,
    type HubOverviewMetrics,
    type PublicApplicationSummary,
  } from '../../types/hub';

  interface Props {
    overview: HubOverviewMetrics;
    applications: PublicApplicationSummary[];
    filters: CatalogFilters;
    checked_at: string;
  }

  let { overview, applications = [], filters, checked_at }: Props = $props();

  let searchQuery = $state('');
  let statusFilter = $state('');
  let loading = $state(false);

  $effect(() => {
    searchQuery = filters?.q ?? '';
    statusFilter = filters?.status ?? '';
  });

  const hasFilter = $derived(Boolean(searchQuery.trim() || statusFilter.trim()));

  function applyFilter(overrides: Partial<CatalogFilters> = {}) {
    const q = overrides.q ?? searchQuery;
    const status = overrides.status ?? statusFilter;
    const params: Record<string, string> = {};
    if (q.trim()) params.q = q.trim();
    if (status.trim()) params.status = status.trim();

    loading = true;
    router.get('/aplikasi', params, {
      only: ['applications', 'filters', 'checked_at'],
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
    applyFilter({ q: '', status: '' });
  }
</script>

<svelte:head>
  <title>Aplikasi Pengguna HUB</title>
</svelte:head>

<section class="bk-hub-section">
  <div class="bk-hub-section-head">
    <div>
      <div class="bk-hub-eyebrow">
        <BkIcon name="grid" />
        <span>Registri Konsumen</span>
      </div>
      <h1 class="bk-hub-h1" style="font-size: clamp(24px, 3vw, 32px);">
        Aplikasi Pengguna HUB
      </h1>
      <p class="bk-hub-lead">
        Tercatat <span class="bk-hub-mono bk-fw-700">{formatNumberId(overview.applications.total)}</span>
        aplikasi terdaftar (<span class="bk-hub-mono">{formatNumberId(overview.applications.active)}</span> aktif,
        <span class="bk-hub-mono">{formatNumberId(overview.applications.suspended)}</span> ditangguhkan) &middot;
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
        <span>Daftarkan via SSO</span>
      </Link>
    </div>
  </div>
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
      placeholder="Cari kode aplikasi, nama, atau unit pengelola…"
      aria-label="Cari aplikasi"
    />
    <BkSelect
      bind:value={statusFilter}
      size="sm"
      options={[
        { value: '', label: 'Semua status' },
        { value: 'active', label: 'Aktif' },
        { value: 'suspended', label: 'Ditangguhkan' },
        { value: 'archived', label: 'Diarsipkan' },
      ]}
      onchange={() => applyFilter({ status: statusFilter })}
    />
    <div class="bk-flex bk-gap-2">
      <BkButton type="outline" size="sm" nativeType="submit" {loading}>Cari</BkButton>
      {#if hasFilter}
        <BkButton type="ghost" size="sm" onclick={resetFilter}>Reset</BkButton>
      {/if}
    </div>
  </form>

  {#if loading}
    <BkSkeleton variant="title" width="40%" class="bk-mb-2" />
    <BkSkeleton variant="text" width="100%" class="bk-mb-2" />
    <BkSkeleton variant="text" width="80%" />
  {:else if applications.length === 0}
    <BkEmpty
      icon="grid"
      title={hasFilter ? 'Aplikasi tidak ditemukan' : 'Belum ada aplikasi terdaftar'}
      text={hasFilter
        ? 'Tidak ada aplikasi yang cocok dengan kata kunci atau filter status.'
        : 'Aplikasi BKPSDM yang menggunakan layanan HUB akan ditampilkan di sini setelah diregistrasi.'}
    >
      {#if hasFilter}
        <BkButton type="outline" size="sm" onclick={resetFilter}>Reset Filter</BkButton>
      {:else}
        <Link href="/masuk" class="bk-btn bk-btn-primary bk-btn-sm">Masuk Portal Admin</Link>
      {/if}
    </BkEmpty>
  {:else}
    <div class="bk-hub-entry-list">
      {#each applications as app (app.code)}
        {@const badge = getStatusPresentation(app.status)}
        <article class="bk-hub-entry-row">
          <div class="bk-hub-entry-top">
            <div class="bk-hub-entry-title-wrap">
              <h2 class="bk-hub-entry-title bk-truncate">{app.name}</h2>
              <div class="bk-hub-entry-meta" style="margin-top: 4px;">
                <span class="bk-hub-code-chip">{app.code}</span>
                <span class="bk-truncate">{app.owner_unit}</span>
              </div>
            </div>
            <BkBadge type={badge.badgeType} soft={badge.soft} dot>{badge.label}</BkBadge>
          </div>
          {#if app.description}
            <p class="bk-fs-xs bk-text-2 bk-hub-clamp-2" style="margin: 0;">{app.description}</p>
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
