<script lang="ts">
  import { BkBadge, BkButton, BkEmpty, BkIcon, BkSkeleton } from '@bkpsdm/ui-kit-svelte';
  import { formatNumberId, getStatusPresentation, type ServiceCoverageRow } from '../types/hub';

  interface Props {
    rows: ServiceCoverageRow[];
    selectedAdapter?: string;
    loading?: boolean;
    onSelectAdapter?: (adapterKey: string) => void;
  }

  let { rows = [], selectedAdapter = '', loading = false, onSelectAdapter }: Props = $props();

  const totalIntegrations = $derived(rows.reduce((sum, r) => sum + r.integration_count, 0));
</script>

<div class="bk-hub-matrix-wrap">
  {#if loading}
    <div style="padding: 20px;">
      <BkSkeleton variant="title" width="42%" class="bk-mb-2" />
      <BkSkeleton variant="text" width="100%" class="bk-mb-2" />
      <BkSkeleton variant="text" width="90%" class="bk-mb-2" />
      <BkSkeleton variant="text" width="76%" />
    </div>
  {:else if rows.length === 0}
    <div style="padding: 24px;">
      <BkEmpty
        icon="database"
        title="Belum ada adapter layanan terdaftar"
        text="Jalankan seeder adapters agar layanan resmi seperti SIM-ASN, SI-ASN, dan TTE tampil di sini."
      />
    </div>
  {:else}
    <div class="bk-hub-matrix-desktop">
      <table class="bk-hub-matrix-table">
        <thead>
          <tr>
            <th>Layanan &amp; Adapter</th>
            <th>Kode</th>
            <th>Jenis</th>
            <th class="is-num">Integrasi</th>
            <th class="is-num">Aktif / Uji / Draf</th>
            <th class="is-num">Endpoint</th>
            <th>Kesiapan</th>
            {#if onSelectAdapter}
              <th class="is-num">Aksi</th>
            {/if}
          </tr>
        </thead>
        <tbody>
          {#each rows as row (row.adapter_key)}
            {@const statusInfo = getStatusPresentation(row.readiness)}
            {@const isSelected = selectedAdapter === row.adapter_key}
            <tr class={isSelected ? 'is-selected' : ''}>
              <td style="max-width: 210px;">
                <div class="bk-fw-700 bk-truncate">{row.adapter_name}</div>
                {#if row.description}
                  <div class="bk-fs-xs bk-text-2 bk-hub-clamp-2" style="margin-top: 2px;">
                    {row.description}
                  </div>
                {/if}
              </td>
              <td>
                <span class="bk-hub-code-chip">{row.adapter_key}</span>
              </td>
              <td style="white-space: nowrap;">
                <span class="bk-hub-mono bk-fs-xs">
                  {row.adapter_kind === 'custom' ? 'Kustom' : 'Generik'} &middot; v{row.adapter_version}
                </span>
              </td>
              <td class="is-num bk-hub-mono bk-fw-700">
                {formatNumberId(row.integration_count)}
              </td>
              <td class="is-num bk-hub-mono">
                {formatNumberId(row.active_count)} / {formatNumberId(row.testing_count)} / {formatNumberId(row.draft_count)}
              </td>
              <td class="is-num bk-hub-mono">
                {formatNumberId(row.endpoint_count)}
              </td>
              <td>
                <BkBadge type={statusInfo.badgeType} soft={statusInfo.soft} dot>
                  {statusInfo.label}
                </BkBadge>
              </td>
              {#if onSelectAdapter}
                <td class="is-num">
                  <BkButton
                    type={isSelected ? 'primary' : 'outline'}
                    size="xs"
                    onclick={() => onSelectAdapter?.(isSelected ? '' : row.adapter_key)}
                  >
                    {isSelected ? 'Tampilkan Semua' : 'Filter'}
                  </BkButton>
                </td>
              {/if}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>

    <div class="bk-hub-matrix-mobile">
      {#each rows as row (row.adapter_key)}
        {@const statusInfo = getStatusPresentation(row.readiness)}
        {@const isSelected = selectedAdapter === row.adapter_key}
        <article class={['bk-hub-matrix-card', isSelected ? 'is-selected' : ''].join(' ')}>
          <div class="bk-hub-entry-top">
            <div class="bk-hub-entry-title-wrap">
              <div class="bk-fw-700 bk-truncate">{row.adapter_name}</div>
              <div class="bk-hub-entry-meta" style="margin-top: 4px;">
                <span class="bk-hub-code-chip">{row.adapter_key}</span>
                <span class="bk-hub-mono">v{row.adapter_version}</span>
              </div>
            </div>
            <BkBadge type={statusInfo.badgeType} soft={statusInfo.soft} dot>
              {statusInfo.label}
            </BkBadge>
          </div>

          {#if row.description}
            <p class="bk-fs-xs bk-text-2 bk-hub-clamp-2" style="margin: 0;">
              {row.description}
            </p>
          {/if}

          <div class="bk-hub-matrix-stats">
            <div class="bk-hub-matrix-stat-cell">
              <div class="bk-hub-telemetry-row-label">Integrasi</div>
              <div class="bk-hub-telemetry-row-val">{formatNumberId(row.integration_count)}</div>
            </div>
            <div class="bk-hub-matrix-stat-cell">
              <div class="bk-hub-telemetry-row-label">Aktif</div>
              <div class="bk-hub-telemetry-row-val">{formatNumberId(row.active_count)}</div>
            </div>
            <div class="bk-hub-matrix-stat-cell">
              <div class="bk-hub-telemetry-row-label">Endpoint</div>
              <div class="bk-hub-telemetry-row-val">{formatNumberId(row.endpoint_count)}</div>
            </div>
          </div>

          {#if onSelectAdapter}
            <div>
              <BkButton
                type={isSelected ? 'primary' : 'outline'}
                size="xs"
                block
                onclick={() => onSelectAdapter?.(isSelected ? '' : row.adapter_key)}
              >
                {isSelected ? 'Hapus Filter Layanan' : `Filter Integrasi ${row.adapter_key}`}
              </BkButton>
            </div>
          {/if}
        </article>
      {/each}
    </div>

    <div
      class="bk-fs-xs bk-text-2"
      style="padding: 10px 16px; border-top: 1px solid var(--bk-border); background: var(--bk-surface-2); display: flex; flex-wrap: wrap; justify-content: space-between; gap: 8px;"
    >
      <span>
        Total <span class="bk-hub-mono bk-fw-700">{formatNumberId(totalIntegrations)}</span> integrasi layanan terhubung di
        <span class="bk-hub-mono bk-fw-700">{formatNumberId(rows.length)}</span> adapter registri.
      </span>
      <span>Kredensial upstream tetap terenkripsi AES-256-GCM dan tidak diekspos ke publik.</span>
    </div>
  {/if}
</div>
