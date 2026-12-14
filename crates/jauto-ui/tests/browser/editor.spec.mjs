import { test,expect } from '@playwright/test';
import { readFile } from 'node:fs/promises';
test.beforeEach(async({page})=>{await page.goto('/');await page.getByRole('button',{name:/Finite automaton/}).click();});
async function add(page,x,y){await page.locator('#automaton-canvas').click({position:{x,y},button:'right'});await expect(page.getByLabel('Name',{exact:true})).toBeFocused();}
test('creates and drags states, flushes drafts and restores one drag with undo',async({page})=>{
  await add(page,160,180);await page.getByLabel('Name',{exact:true}).fill(' first 😀 ');await add(page,360,180);await expect(page.locator('[data-state-id="s0"] text')).toHaveText(' first 😀 ');
  const before=await page.locator('[data-state-id="s1"]').getAttribute('transform');const canvas=await page.locator('#automaton-canvas').boundingBox();await page.mouse.move(canvas.x+360,canvas.y+180);await page.mouse.down();await page.mouse.move(canvas.x+440,canvas.y+260,{steps:5});await page.mouse.up();await expect(page.locator('[data-state-id="s1"]')).not.toHaveAttribute('transform',before);await page.getByRole('button',{name:'Undo',exact:true}).click();await expect(page.locator('[data-state-id="s1"]')).toHaveAttribute('transform',before);
});
test('draws a transition and focuses its label; save includes pending whitespace',async({page})=>{
  await add(page,160,180);await add(page,360,180);const canvas=await page.locator('#automaton-canvas').boundingBox();await page.keyboard.down('Shift');await page.mouse.move(canvas.x+160,canvas.y+180);await page.mouse.down();await page.mouse.move(canvas.x+360,canvas.y+180,{steps:5});await page.mouse.up();await page.keyboard.up('Shift');await expect(page.locator('#transition-read')).toBeFocused();await page.locator('#transition-read').fill(' a ');
  const event=page.waitForEvent('download');await page.keyboard.press('Control+s');const download=await event;const xml=await readFile(await download.path(),'utf8');expect(xml).toContain('<read> a </read>');expect(xml.match(/<state /g)).toHaveLength(2);await expect(page.locator('.graph-edge text')).toHaveText(' a ');
});
test('keyboard editing and IME never delete the selected graph state',async({page})=>{
  await add(page,160,180);const input=page.getByLabel('Name',{exact:true});await input.fill('q0');await input.press('Backspace');await expect(page.locator('[data-state-id]')).toHaveCount(1);await input.dispatchEvent('keydown',{key:'Delete',isComposing:true,bubbles:true});await expect(page.locator('[data-state-id]')).toHaveCount(1);await page.getByRole('button',{name:'Apply changes'}).click();await page.locator('#automaton-canvas').focus();await page.keyboard.press('Delete');await expect(page.locator('[data-state-id]')).toHaveCount(0);
});
test('supports the semantic editor and actual diagram PNG export',async({page})=>{
  await page.getByText('Accessible graph editor',{exact:true}).click();await page.getByRole('button',{name:'Create state',exact:true}).click();await page.getByLabel('Final state',{exact:true}).check();await page.getByRole('button',{name:'Apply changes'}).click();await page.getByLabel('Transition source').selectOption('s0');await page.getByLabel('Transition target').selectOption('s0');await page.getByRole('button',{name:'Create transition'}).click();await expect(page.locator('.graph-edge path')).toHaveCount(1);
  const event=page.waitForEvent('download');await page.getByRole('button',{name:'File',exact:true}).click();await page.getByRole('button',{name:'Export PNG'}).click();const png=await readFile(await (await event).path());expect(Array.from(png.subarray(0,8))).toEqual([137,80,78,71,13,10,26,10]);expect(png.length).toBeGreaterThan(1000);
});
