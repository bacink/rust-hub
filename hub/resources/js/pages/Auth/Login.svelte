<script lang="ts">
  import { Link } from '@inertiajs/svelte';
  import { BkAlert, BkBadge, BkIcon } from '@bkpsdm/ui-kit-svelte';

  interface Props {
    sso_provider: string;
    sso_flow: string;
    sso_ready: boolean;
  }

  let { sso_provider, sso_flow, sso_ready }: Props = $props();
</script>

<svelte:head>
  <title>Masuk Portal Admin</title>
</svelte:head>

<div class="bk-hub-narrow">
  <section class="bk-hub-panel">
    <div class="bk-hub-eyebrow">
      <BkIcon name="lock" />
      <span>Autentikasi Portal HUB</span>
    </div>

    <div class="bk-hub-entry-top" style="margin-bottom: 12px;">
      <h1 class="bk-hub-h1" style="font-size: 26px;">Masuk lewat SSO SIM-ASN</h1>
      <BkBadge type={sso_ready ? 'success' : 'info'} soft dot>
        {sso_ready ? 'Aktif' : 'Menunggu T21'}
      </BkBadge>
    </div>

    <p class="bk-fs-sm bk-text-2" style="margin: 0 0 16px; line-height: 1.6;">
      Sesuai keputusan arsitektur <strong>ADR-012</strong>, Admin HUB, Operator, dan Auditor masuk ke
      portal pengelolaan menggunakan delegasi OAuth SIM-ASN. HUB tidak menyimpan kata sandi lokal untuk
      pengguna portal.
    </p>

    <BkAlert type="info" title="Status Integrasi SSO Portal" class="bk-mb-4">
      Alur otorisasi <span class="bk-hub-mono">{sso_flow}</span> ke
      <strong>{sso_provider}</strong> dijadwalkan aktif pada tahap T21 setelah konektor SIM-ASN terpasang.
    </BkAlert>

    <div class="bk-hub-policy-list bk-mb-4">
      <div class="bk-hub-policy-item">
        <span class="bk-hub-policy-icon"><BkIcon name="shield" /></span>
        <div>
          <div class="bk-fw-700 bk-fs-xs">Peran Lokal Tetap Terisolasi</div>
          <div class="bk-fs-xs bk-text-2">
            SIM-ASN memverifikasi identitas ASN, sedangkan hak akses
            <span class="bk-hub-mono">hub_admin / hub_operator / hub_auditor</span> diatur di tabel lokal HUB.
          </div>
        </div>
      </div>

      <div class="bk-hub-policy-item">
        <span class="bk-hub-policy-icon"><BkIcon name="alert" /></span>
        <div>
          <div class="bk-fw-700 bk-fs-xs">Akun Break-Glass Darurat</div>
          <div class="bk-fs-xs bk-text-2">
            Jika layanan SIM-ASN mengalami gangguan, hanya satu akun darurat teraudit yang dapat digunakan oleh administrator.
          </div>
        </div>
      </div>
    </div>

    <div class="bk-flex bk-gap-2" style="flex-wrap: wrap;">
      <Link href="/" class="bk-btn bk-btn-primary">
        <BkIcon name="home" />
        <span>Kembali ke Ringkasan HUB</span>
      </Link>
      <Link href="/integrasi" class="bk-btn bk-btn-outline">
        <BkIcon name="activity" />
        <span>Lihat Katalog Integrasi</span>
      </Link>
    </div>
  </section>
</div>
