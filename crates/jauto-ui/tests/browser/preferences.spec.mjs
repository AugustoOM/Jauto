import { test, expect } from '@playwright/test';

test('theme and keyboard focus work without touching recovery', async ({ page }) => {
  await page.goto('/');
  const theme = page.getByRole('button', { name: 'Light theme' });
  await theme.focus();
  await expect(theme).toHaveCSS('outline-style', 'solid');
  await theme.press('Enter');
  await expect(page.locator('#app-root')).toHaveAttribute('data-theme', 'light');
  await page.reload();
  await expect(page.getByRole('button', { name: 'Dark theme' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Resume current document' })).toHaveCount(0);
});

test('Spanish file actions and language selection persist independently', async ({ page }) => {
  await page.goto('/');
  await page.getByLabel('Language').selectOption('es');
  await expect(page.locator('html')).toHaveAttribute('lang', 'es');
  await page.reload();
  await expect(page.locator('.wordmark')).toHaveJSProperty('naturalWidth', 1254);
  for (const name of [/Autómata finito/, /Autómata de pila/, /Máquina de Turing/]) {
    await page.getByRole('button', { name }).click();
    await expect(page.getByRole('button', { name: 'Guardar', exact: true })).toBeVisible();
    await page.getByRole('button', { name: 'Inicio de Jauto' }).click();
  }
  await page.getByRole('button', { name: /Autómata finito/ }).click();
  await page.locator('#automaton-canvas').click({position:{x:180,y:160},button:'right'});
  await page.getByRole('button', { name: 'Inicio de Jauto' }).click();
  await page.getByRole('button', { name: 'Cancelar' }).click();
  await page.getByRole('button', { name: 'Inicio de Jauto' }).click();
  const download = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Guardar cambios' }).click();
  await download;
  await page.getByRole('button', { name: /Continuar documento/ }).click();
  await page.getByLabel('Idioma').selectOption('en');
  await expect(page.locator('[data-state-id]')).toHaveCount(1);
  await expect(page.getByRole('button', { name: 'Save', exact: true })).toBeVisible();
});
