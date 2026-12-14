import {test,expect} from '@playwright/test';
import {readFile} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import {createHash} from 'node:crypto';

async function create(page){await page.goto('/');await page.getByRole('button',{name:/Finite automaton/}).click();await page.locator('.empty-canvas').getByRole('button',{name:'Add state',exact:true}).click();}

test('global shortcuts work from Home and immediately after creating an empty document',async({page})=>{
  await page.goto('/');await expect(page.getByRole('heading',{name:/Design and simulate/})).toBeVisible();await page.keyboard.press('Control+n');await expect(page.getByRole('button',{name:'Save',exact:true})).toBeVisible();
  const pending=page.waitForEvent('download');await page.keyboard.press('Control+s');const download=await pending;expect(await readFile(await download.path(),'utf8')).toContain('<type>fa</type>');
  await page.keyboard.press('Alt+ArrowLeft');await expect(page.getByRole('heading',{name:/Design and simulate/})).toBeVisible();await page.keyboard.press('Control+n');await expect(page.getByRole('button',{name:'Save',exact:true})).toBeVisible();
});

test('canceling unsaved changes restores the invoking control and shields the graph from Delete',async({page})=>{
  await create(page);const trigger=page.getByRole('button',{name:/Jauto home/});await trigger.click();await expect(page.getByRole('dialog')).toBeVisible();
  await page.keyboard.press('Delete');await expect(page.locator('[data-state-id]')).toHaveCount(1);await page.keyboard.press('Escape');await expect(page.getByRole('dialog')).toHaveCount(0);await expect(trigger).toBeFocused();
});

test('PNG includes the whole graph outside the viewport and decodes successfully',async({page},testInfo)=>{
  await page.goto('/');const picker=page.waitForEvent('filechooser');await page.getByRole('button',{name:'Open',exact:true}).click();await (await picker).setFiles(fileURLToPath(new URL('../fixtures/export.jff',import.meta.url)));
  await expect(page.getByText('2 states · 3 transitions',{exact:true})).toBeVisible();await expect(page.locator('[data-state-id]')).toHaveCount(0);
  const pending=page.waitForEvent('download');await page.getByRole('button',{name:'File',exact:true}).click();await page.getByRole('button',{name:'Export PNG'}).click();const download=await pending;await download.saveAs(testInfo.outputPath('diagram.png'));const png=await readFile(await download.path());
  expect(createHash('sha256').update(png).digest('hex')).toBe((await readFile(new URL('../fixtures/export.sha256',import.meta.url),'utf8')).trim());
  const dimensions=await page.evaluate(async(bytes)=>{const bitmap=await createImageBitmap(new Blob([new Uint8Array(bytes)],{type:'image/png'}));return {width:bitmap.width,height:bitmap.height};},Array.from(png));
  expect(dimensions.width).toBeGreaterThan(2300);expect(dimensions.height).toBeGreaterThan(400);
});

test('recovers uncommitted inspector text after reload and clears recovery after save',async({page})=>{
  await create(page);await page.getByLabel('Name',{exact:true}).fill(' pending recovery Ω ');
  await page.reload();await page.getByRole('button',{name:'Resume current document'}).click();
  const recovered=page.locator('[data-state-id="s0"]');
  await expect(recovered.locator('text')).toHaveAttribute('aria-label',' pending recovery Ω ');
  await recovered.click();
  await expect(page.getByLabel('Name',{exact:true})).toHaveValue(' pending recovery Ω ');
  const download=page.waitForEvent('download');await page.getByRole('button',{name:'Save',exact:true}).click();
  expect(await readFile(await (await download).path(),'utf8')).toContain('name=" pending recovery Ω "');
  await page.reload();await expect(page.getByRole('button',{name:'Resume current document'})).toHaveCount(0);
});

test('save changes continues the pending action and exports the inspector draft',async({page})=>{
  await create(page);await page.getByLabel('Name',{exact:true}).fill(' last edit ');await page.getByRole('button',{name:/Jauto home/}).click();
  const download=page.waitForEvent('download');await page.getByRole('button',{name:'Save changes',exact:true}).click();
  expect(await readFile(await (await download).path(),'utf8')).toContain('name=" last edit "');await expect(page.getByRole('heading',{name:/Design and simulate/})).toBeVisible();
});


test('modal Escape restores focus without passing Delete to the graph',async({page})=>{
  await create(page);const trigger=page.getByRole('button',{name:'Conversions',exact:true});await trigger.click();await expect(page.getByRole('dialog')).toBeVisible();
  await page.keyboard.press('Delete');await expect(page.locator('[data-state-id]')).toHaveCount(1);await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toHaveCount(0);await expect(trigger).toBeFocused();
});


test('resize refreshes culling when the viewport grows',async({page})=>{
  await page.setViewportSize({width:900,height:800});await page.goto('/');const file=page.waitForEvent('filechooser');await page.getByRole('button',{name:'Open',exact:true}).click();
  await (await file).setFiles({name:'wide.jff',mimeType:'application/xml',buffer:Buffer.from('<structure><type>fa</type><automaton><state id="0" name="left"><x>160</x><y>180</y><initial/></state><state id="1" name="right"><x>1200</x><y>180</y><final/></state></automaton></structure>')});
  await expect(page.locator('[data-state-id="1"]')).toHaveCount(0);await page.setViewportSize({width:1800,height:800});await expect(page.locator('[data-state-id="1"]')).toHaveCount(1);
});

test('eight tape edits survive save and undo restores tape count',async({page})=>{
  await page.goto('/');await page.getByRole('button',{name:/Turing machine/}).click();await page.locator('.empty-canvas').getByRole('button',{name:'Add state',exact:true}).click();await page.getByLabel('Number of tapes').selectOption('8');
  await page.getByText('Accessible graph editor',{exact:true}).click();await page.getByLabel('Transition source').selectOption('s0');await page.getByLabel('Transition target').selectOption('s0');await page.getByRole('button',{name:'Create transition'}).click();
  await expect(page.locator('.inspector fieldset')).toHaveCount(8);
  const last=page.locator('.inspector fieldset').last();await last.getByLabel('Write',{exact:true}).fill('X');
  const download=page.waitForEvent('download');await page.getByRole('button',{name:'Save',exact:true}).click();const xml=await readFile(await (await download).path(),'utf8');expect(xml).toContain('<tapes>8</tapes>');expect(xml).toContain('<write tape="8">X</write>');
  await page.getByRole('button',{name:'Undo',exact:true}).click();await expect(last.getByLabel('Write',{exact:true})).toHaveValue('');
});


