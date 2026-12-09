<script lang="ts">
  import { Link, router } from '@inertiajs/svelte';
  import { BkBadge, BkButton, BkIcon } from '@bkpsdm/ui-kit-svelte';
  import CatalogDirectory from '../components/CatalogDirectory.svelte';
  import RegistryStatusChecker from '../components/RegistryStatusChecker.svelte';
  import ServiceCoverageTable from '../components/ServiceCoverageTable.svelte';
  import {
    formatNumberId,
    type CatalogFilters,
    type HubOverviewMetrics,
    type PublicApplicationSummary,
    type PublicIntegrationSummary,
    type ServiceCoverageRow,
  } from '../types/hub';

  interface Props {
    overview: HubOverviewMetrics;
    service_matrix: ServiceCoverageRow[];
    integrations: PublicIntegrationSummary[];
    applications: PublicApplicationSummary[];
    filters: CatalogFilters;
    checked_at: string;
  }

  let {
    overview,
    service_matrix = [],
    integrations = [],
    applications = [],
    filters,
    checked_at,
  }: Props = $props();

  let refreshing = $state(false);
  let selectedAdapter = $state('');

  $effect(() => {
    selectedAdapter = filters?.adapter ?? '';
  });

  function refreshMetrics() {
    refreshing = true;
    router.reload({
      only: ['overview', 'service_matrix', 'integrations', 'applications', 'checked_at'],
      onFinish: () => {
        refreshing = false;
      },
    });
  }

  function handleSelectAdapter(adapterKey: string) {
    selectedAdapter = adapterKey;
    const params: Record<string, string> = {};
    if (filters?.q?.trim()) params.q = filters.q.trim();
    if (filters?.status?.trim()) params.status = filters.status.trim();
    if (adapterKey) params.adapter = adapterKey;

    router.get('/', params, {
      only: ['integrations', 'filters'],
      preserveState: true,
      preserveScroll: true,
      replace: true,
    });
  }
</script>

<svelte:head>
  <title>Beranda Registri &amp; Integrasi</title>
</svelte:head>

<!-- 1. Asymmetric Operational Header + Live Telemetry Panel -->
<section class="bk-hub-section bk-hub-hero-grid" aria-label="Ringkasan platform BKPSDM HUB">
  <div class="bk-hub-panel bk-hub-hero-intro">
    <div>
      <div class="bk-hub-eyebrow">
        <BkIcon name="shield" />
        <span>BKPSDM Kabupaten Karawang &middot; Gateway Integrasi Terpusat</span>
      </div>
      <h1 class="bk-hub-h1">Registri Aplikasi &amp; Integrasi Layanan</h1>
      <p class="bk-hub-lead">
        Satu titik kontrol untuk menghubungkan aplikasi internal BKPSDM dengan layanan inti seperti
        <strong>SIM-ASN</strong>, <strong>SI-ASN BKN</strong>, <strong>TTE</strong>, dan API mitra
        tanpa menanam kredensial di tiap aplikasi.
      </p>
    </div>

    <div>
      <div class="bk-hub-hero-actions">
        <Link href="/integrasi" class="bk-btn bk-btn-primary">
          <BkIcon name="activity" />
          <span>Telusuri Integrasi</span>
        </Link>
        <Link href="/aplikasi" class="bk-btn bk-btn-outline">
          <BkIcon name="grid" />
          <span>Daftar Aplikasi</span>
        </Link>
        <BkButton
          type="ghost"
          icon="refresh"
          loading={refreshing}
          onclick={refreshMetrics}
        >
          {refreshing ? 'Menyegarkan…' : 'Segarkan Data'}
        </BkButton>
      </div>

      <div class="bk-hub-hero-meta">
        <span class="bk-hub-hero-meta-item">
          <BkIcon name="lock" />
          <span>Kredensial terenkripsi AES-256-GCM (ADR-010)</span>
        </span>
        <span class="bk-hub-hero-meta-item">
          <BkIcon name="clock" />
          <span>Pembaruan: <span class="bk-hub-mono">{checked_at}</span></span>
        </span>
      </div>
    </div>
  </div>

  <aside class="bk-hub-telemetry" aria-label="Telemetri langsung registri HUB">
    <div class="bk-hub-telemetry-head">
      <div>
        <div class="bk-fw-700 bk-fs-sm">Telemetri Langsung HUB</div>
        <div class="bk-fs-xs bk-text-2">Dihitung langsung dari skema PostgreSQL</div>
      </div>
      <BkBadge type={overview.database_ok ? 'success' : 'danger'} soft dot>
        {overview.database_ok ? 'Tersambung' : 'Terputus'}
      </BkBadge>
    </div>

    <div class="bk-hub-kpi-pair">
      <div class="bk-hub-kpi-box">
        <div class="bk-hub-kpi-label">Aplikasi Pengguna HUB</div>
        <div class="bk-hub-kpi-num">{formatNumberId(overview.applications.total)}</div>
        <div class="bk-hub-kpi-foot">
          <span class="bk-hub-mono bk-fw-700">{formatNumberId(overview.applications.active)}</span> aktif
          &middot;
          <span class="bk-hub-mono">{formatNumberId(overview.applications.suspended)}</span> ditangguhkan
        </div>
      </div>

      <div class="bk-hub-kpi-box">
        <div class="bk-hub-kpi-label">Integrasi Layanan</div>
        <div class="bk-hub-kpi-num">{formatNumberId(overview.integrations.total)}</div>
        <div class="bk-hub-kpi-foot">
          <span class="bk-hub-mono bk-fw-700">{formatNumberId(overview.integrations.active)}</span> aktif
          &middot;
          <span class="bk-hub-mono">{formatNumberId(overview.integrations.testing)}</span> uji coba
        </div>
      </div>
    </div>

    <div class="bk-hub-telemetry-rows">
      <div class="bk-hub-telemetry-row">
        <span class="bk-hub-telemetry-row-label">Adapter Terdaftar</span>
        <span class="bk-hub-telemetry-row-val">
          {formatNumberId(overview.adapters.total)} ({formatNumberId(overview.adapters.custom)} kustom)
        </span>
      </div>
      <div class="bk-hub-telemetry-row">
        <span class="bk-hub-telemetry-row-label">Endpoint Aktif</span>
        <span class="bk-hub-telemetry-row-val">
          {formatNumberId(overview.endpoints.total)} ({formatNumberId(overview.endpoints.inbound)} masuk)
        </span>
      </div>
      <div class="bk-hub-telemetry-row">
        <span class="bk-hub-telemetry-row-label">Integrasi Platform</span>
        <span class="bk-hub-telemetry-row-val">{formatNumberId(overview.integrations.platform_owned)}</span>
      </div>
      <div class="bk-hub-telemetry-row">
        <span class="bk-hub-telemetry-row-label">Integrasi Khusus App</span>
        <span class="bk-hub-telemetry-row-val">{formatNumberId(overview.integrations.app_owned)}</span>
      </div>
    </div>
  </aside>
</section>

<!-- 2. Service & Adapter Coverage Matrix (SIM-ASN, SI-ASN, TTE, Generic REST) -->
<section class="bk-hub-section" aria-labelledby="coverage-heading">
  <div class="bk-hub-section-head">
    <div>
      <h2 id="coverage-heading" class="bk-hub-section-title">
        Cakupan Layanan &amp; Integrasi HUB
      </h2>
      <p class="bk-hub-section-sub">
        Jumlah konfigurasi integrasi HUB ke layanan eksternal termasuk SIM-ASN, SI-ASN, TTE, dan konektor REST generik.
      </p>
    </div>
    {#if selectedAdapter}
      <BkButton type="outline" size="xs" onclick={() => handleSelectAdapter('')}>
        Hapus filter: {selectedAdapter}
      </BkButton>
    {/if}
  </div>

  <ServiceCoverageTable
    rows={service_matrix}
    {selectedAdapter}
    loading={refreshing}
    onSelectAdapter={handleSelectAdapter}
  />
</section>

<!-- 3. Operational Workspace: Directory + Registry Status Checker -->
<section class="bk-hub-section bk-hub-workspace-grid" aria-label="Direktori dan verifikasi kode">
  <CatalogDirectory
    {integrations}
    {applications}
    serviceMatrix={service_matrix}
    {filters}
    baseUrl="/"
    onlyProps={['integrations', 'applications', 'filters']}
  />

  <div class="bk-hub-sidebar-stack">
    <RegistryStatusChecker />

    <aside class="bk-hub-panel" aria-labelledby="governance-title">
      <h2 id="governance-title" class="bk-hub-section-title">Arsitektur &amp; Keamanan Terkunci</h2>
      <p class="bk-hub-section-sub bk-mb-4">
        Ringkasan kontrol teknis yang ditegakkan pada seluruh koneksi HUB.
      </p>

      <div class="bk-hub-policy-list">
        <div class="bk-hub-policy-item">
          <span class="bk-hub-policy-icon"><BkIcon name="lock" /></span>
          <div style="min-width: 0;">
            <div class="bk-fw-700 bk-fs-xs">Kredensial Write-Only (ADR-010)</div>
            <div class="bk-fs-xs bk-text-2">
              Rahasia dienkripsi AES-256-GCM dengan key ring dan tidak pernah muncul di API atau halaman publik.
            </div>
          </div>
        </div>

        <div class="bk-hub-policy-item">
          <span class="bk-hub-policy-icon"><BkIcon name="shield" /></span>
          <div style="min-width: 0;">
            <div class="bk-fw-700 bk-fs-xs">Isolasi Aplikasi Ketat (ADR-004)</div>
            <div class="bk-fs-xs bk-text-2">
              Token JWT aplikasi terikat ke <span class="bk-hub-mono">application_id</span>; akses lintas entitas ditolak 404.
            </div>
          </div>
        </div>

        <div class="bk-hub-policy-item">
          <span class="bk-hub-policy-icon"><BkIcon name="user" /></span>
          <div style="min-width: 0;">
            <div class="bk-fw-700 bk-fs-xs">Portal Admin via SSO SIM-ASN (ADR-012)</div>
            <div class="bk-fs-xs bk-text-2">
              Akses operasional memakai delegasi OAuth2 + PKCE SIM-ASN tanpa kata sandi lokal.
            </div>
          </div>
        </div>
      </div>
    </aside>
  </div>
</section>
