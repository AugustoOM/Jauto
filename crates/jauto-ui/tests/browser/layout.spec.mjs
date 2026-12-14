import { test, expect } from '@playwright/test';

test('folding the inspector preserves pending input and returns keyboard focus', async ({page}) => {
  await page.goto('/');
  await page.getByRole('button',{name:/Finite automaton/}).click();
  await page.locator('.empty-canvas button').click();
  await page.getByLabel('Name',{exact:true}).fill(' draft Ω ');
  await page.getByLabel('Name',{exact:true}).press('Escape');
  const toggle=page.locator('#toggle-inspector');
  await expect(toggle).toBeFocused();
  await expect(toggle).toHaveAttribute('aria-expanded','false');
  await toggle.press('Enter');
  await expect(page.getByLabel('Name',{exact:true})).toHaveValue(' draft Ω ');
  await page.getByLabel('Language').selectOption('es');
  await expect(page.getByLabel('Nombre',{exact:true})).toHaveValue(' draft Ω ');
  await page.getByRole('button',{name:'Aplicar cambios'}).click();
  await expect(page.locator('.graph-node text')).toHaveText('draft Ω');
  await page.setViewportSize({width:768,height:1024});
  await expect(page.locator('.inspector')).toHaveCount(0);
  await toggle.click();
  await expect(page.locator('.inspector')).toHaveCSS('position','absolute');
  await page.getByRole('button',{name:'Cerrar',exact:true}).click();
  await expect(toggle).toBeFocused();
});
