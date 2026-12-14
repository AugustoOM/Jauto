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
