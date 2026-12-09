<script lang="ts">
  import { Link } from '@inertiajs/svelte';
  import { BkBadge, BkIcon } from '@bkpsdm/ui-kit-svelte';

  interface Props {
    status?: number;
    message?: string;
    error?: { status?: number; message?: string };
  }

  let { status, message, error }: Props = $props();

  const code = $derived(error?.status ?? status ?? 404);
  const title = $derived(code === 404 ? 'Halaman Tidak Ditemukan' : 'Terjadi Kendala Permintaan');
  const detail = $derived(
    error?.message ??
      message ??
      'Rute yang Anda akses tidak tersedia pada portal publik BKPSDM HUB.',
  );
</script>

<svelte:head>
  <title>{code} — {title}</title>
</svelte:head>

<div class="bk-hub-narrow">
  <section class="bk-hub-panel">
    <div class="bk-hub-entry-top" style="margin-bottom: 12px;">
      <span class="bk-hub-eyebrow" style="margin-bottom: 0;">
        <BkIcon name="alert" />
        <span>Respons HTTP</span>
      </span>
      <BkBadge type={code >= 500 ? 'danger' : 'warning'} soft>
        <span class="bk-hub-mono">{code}</span>
      </BkBadge>
    </div>

    <h1 class="bk-hub-h1" style="font-size: 26px;">{title}</h1>
    <p class="bk-fs-sm bk-text-2" style="margin: 10px 0 20px; line-height: 1.6;">
      {detail}
    </p>

    <div class="bk-flex bk-gap-2" style="flex-wrap: wrap;">
      <Link href="/" class="bk-btn bk-btn-primary">
        <BkIcon name="home" />
        <span>Kembali ke Beranda HUB</span>
      </Link>
      <Link href="/integrasi" class="bk-btn bk-btn-outline">
        <BkIcon name="activity" />
        <span>Lihat Integrasi</span>
      </Link>
    </div>
  </section>
</div>
