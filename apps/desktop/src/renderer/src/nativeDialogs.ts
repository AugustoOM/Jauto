import { invoke } from '@tauri-apps/api/core';

export function confirmWithJauto(message: string): Promise<boolean> {
  return invoke<boolean>('confirm_dialog', { message });
}

export async function showJautoError(message: string): Promise<void> {
  await invoke('show_error_dialog', { message });
}
