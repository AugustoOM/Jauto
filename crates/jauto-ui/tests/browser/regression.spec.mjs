import {test,expect} from '@playwright/test';
import {readFile} from 'node:fs/promises';

async function create(page){await page.goto('/');await page.getByRole('button',{name:/Finite automaton/}).click();await page.locator('.empty-canvas').getByRole('button',{name:'Add state',exact:true}).click();}

test('recovers uncommitted inspector text after reload and clears recovery after save',async({page})=>{
  await create(page);await page.getByLabel('Name',{exact:true}).fill(' pending recovery Ω ');
  await page.reload();await page.getByRole('button',{name:'Resume current document'}).click();
  await expect(page.locator('[data-state-id="s0"] text')).toHaveText(' pending recovery Ω ');
  const download=page.waitForEvent('download');await page.getByRole('button',{name:'Save',exact:true}).click();await download;
  await page.reload();await expect(page.getByRole('button',{name:'Resume current document'})).toHaveCount(0);
});

test('save changes continues the pending action and exports the inspector draft',async({page})=>{
  await create(page);await page.getByLabel('Name',{exact:true}).fill(' last edit ');await page.getByRole('button',{name:/Jauto Automata/}).click();
  const download=page.waitForEvent('download');await page.getByRole('button',{name:'Save changes',exact:true}).click();
  expect(await readFile(await (await download).path(),'utf8')).toContain('name=" last edit "');await expect(page.getByRole('heading',{name:/From an idea/})).toBeVisible();
});


test('modal Escape restores focus without passing Delete to the graph',async({page})=>{
  await create(page);const trigger=page.getByRole('button',{name:'Conversions',exact:true});await trigger.click();await expect(page.getByRole('dialog')).toBeVisible();
  await page.keyboard.press('Delete');await expect(page.locator('[data-state-id]')).toHaveCount(1);await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toHaveCount(0);await expect(trigger).toBeFocused();
});


