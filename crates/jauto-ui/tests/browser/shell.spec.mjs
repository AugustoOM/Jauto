import { test,expect } from '@playwright/test';
import { readFile } from 'node:fs/promises';
test.beforeEach(async({page})=>{await page.goto('/');await expect(page.getByRole('heading',{name:/Design and simulate/})).toBeVisible();});
test('creates all model families and exposes save in the shared toolbar',async({page})=>{
  for(const name of ['Finite automaton','Pushdown automaton','Turing machine']){await page.getByRole('button',{name:new RegExp(name)}).click();await expect(page.getByRole('button',{name:'Save',exact:true})).toBeVisible();await page.getByRole('button',{name:/Jauto home/}).click();}
});
test('downloads a valid JFF and keeps Save As available',async({page})=>{
  await page.getByRole('button',{name:/Finite automaton/}).click();const event=page.waitForEvent('download');await page.getByRole('button',{name:'Save',exact:true}).click();const download=await event;expect(await readFile(await download.path(),'utf8')).toContain('<type>fa</type>');await page.getByRole('button',{name:'File',exact:true}).click();await expect(page.getByRole('button',{name:'Save as',exact:true})).toBeEnabled();
});
test('protects unsaved changes with cancel and discard',async({page})=>{
  await page.getByRole('button',{name:/Finite automaton/}).click();await page.locator('.empty-canvas').getByRole('button',{name:'Add state'}).click();await expect(page.getByText('1 states · 0 transitions')).toBeVisible();await page.getByRole('button',{name:/Jauto home/}).click();await expect(page.getByRole('dialog')).toBeVisible();await page.getByRole('button',{name:'Cancel',exact:true}).click();await expect(page.getByRole('dialog')).toHaveCount(0);await page.getByRole('button',{name:'Save',exact:true}).isVisible();await page.getByRole('button',{name:/Jauto home/}).click();await page.getByRole('button',{name:'Discard',exact:true}).click();await expect(page.getByRole('heading',{name:/Design and simulate/})).toBeVisible();
});
test('opens an existing foreign graph and reports import diagnostics',async({page})=>{
  const choose=page.waitForEvent('filechooser');await page.getByRole('button',{name:'Open',exact:true}).click();await (await choose).setFiles({name:'foreign.jff',mimeType:'application/xml',buffer:Buffer.from('<structure><type>fa</type><automaton/></structure>')});await expect(page.getByText('foreign.jff', {exact:true})).toBeVisible();await expect(page.getByText(/initial state/i)).toBeVisible();
});
