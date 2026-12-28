import { invoke } from '@tauri-apps/api/core';
import { isTauriRuntime } from '@/services/api';

export function normalizeExternalLink(rawUrl: string): string | null {
  const trimmed = rawUrl.trim();
  if (!trimmed || !/^(https?:|mailto:)/i.test(trimmed)) return null;
  return trimmed;
}

export async function openExternalLink(rawUrl: string): Promise<void> {
  const href = normalizeExternalLink(rawUrl);
  if (!href) throw new Error('Unsupported link URL');

  if (isTauriRuntime()) {
    await invoke('open_external_url_cmd', { url: href });
    return;
  }

  if (/^mailto:/i.test(href)) {
    window.location.href = href;
  } else {
    window.open(href, '_blank', 'noopener,noreferrer');
  }
}
