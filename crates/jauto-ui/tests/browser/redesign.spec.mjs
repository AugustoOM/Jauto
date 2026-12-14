import { test, expect } from '@playwright/test';
import { readFile } from 'node:fs/promises';

const button = (page, name) => page.getByRole('button', { name, exact: true });

for (const [width, height, touch] of [[1440,900,false],[1280,720,false],[1024,768,true],[768,1024,true],[640,360,false]]) {
  test.describe(`viewport ${width} × ${height}`, () => {
    test.use({ viewport:{width,height}, hasTouch:touch, locale:'es-AR' });
    test('both themes and languages keep file controls and canvas usable', async ({ page }) => {
      const errors=[];
      page.on('pageerror', e=>errors.push(e.message));
      await page.goto('/');
      await expect(page.getByLabel('Idioma')).toHaveValue('es');
      const chooser=page.waitForEvent('filechooser');
      await button(page,'Abrir').click();
      const xml='<structure><type>fa</type><automaton><state id="0" name="q0"><x>160</x><y>100</y><initial/><final/></state></automaton></structure>';
      await (await chooser).setFiles({name:'Autómata con un nombre largo '.repeat(6)+'.jff',mimeType:'application/xml',buffer:Buffer.from(xml)});
      const svg=page.locator('#automaton-canvas');
      await expect(svg).toBeVisible();
      await expect(page.locator('#toggle-inspector')).toHaveAttribute('aria-expanded',String(width>=860));
      for(const lang of ['es','en']){
        await page.locator('.language select').selectOption(lang);
        for (const theme of ['light','dark']){
          await page.locator('.preferences button').click();
          await expect(page.locator('.app')).toHaveAttribute('data-theme',theme);
          expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
          const box=await svg.boundingBox();
          expect(box.width).toBeGreaterThanOrEqual(560);
          expect(box.height).toBeGreaterThanOrEqual(200);
          await expect(page.locator('.app-header .primary')).toBeInViewport();
          if (touch) {
            for (const btn of await page.locator('.tool-group button').all()) {
              const rect=await btn.boundingBox();
              expect(Math.min(rect.width,rect.height)).toBeGreaterThanOrEqual(44);
            }
          }
        }
      }
      if(touch){
        await page.locator('.tool-group button').nth(1).tap();
        await svg.tap({position:{x:285,y:120}});
        await expect(page.locator('[data-state-id]')).toHaveCount(2);
      }
      expect(errors).toEqual([]);
    });
  });
}

test('keyboard-only graph creation, simulation and save', async ({page})=>{
  await page.goto('/');
  await expect(page.locator('.machine-card').first()).toBeVisible();
  const key=k=>page.keyboard.press(k);
  async function tabTo(locator){
    for(let i=0;i<55;i++){
      if(await locator.evaluate(el=>el===document.activeElement))return;
      await key('Tab');
    }
    throw Error('Keyboard cannot reach '+locator);
  }
  await tabTo(page.locator('.machine-card').first());await key('Enter');
  await tabTo(page.locator('.semantic-panel summary'));await key('Enter');
  for(let i=0;i<2;i++){
    await tabTo(button(page,'Create state'));await key('Enter');
    await expect(page.getByLabel('Name',{exact:true})).toBeFocused();
  }
  await tabTo(page.getByLabel('Final state'));await key('Space');
  await tabTo(button(page,'Apply changes'));await key('Enter');
  await tabTo(page.getByLabel('Transition source'));await key('ArrowDown');
  await tabTo(page.getByLabel('Transition target'));await key('End');
  await tabTo(button(page,'Create transition'));await key('Enter');
  await expect(page.locator('#transition-read')).toBeFocused();
  await tabTo(button(page,'Reset'));await key('Enter');
  await expect(page.locator('.status-badge')).toHaveText('accepted');
  const file=page.waitForEvent('download'); await key('Control+s');
  const saved=await readFile(await (await file).path(),'utf8');
  expect(saved.match(/<state /g)).toHaveLength(2);
  expect(saved).toContain('<transition>');
});

test('invalid coordinates keep the draft and point to the affected field',async({page})=>{
  await page.goto('/');
  await page.locator('.machine-card').first().click();
  await page.locator('.empty-canvas button').click();
  await page.locator('#state-name').fill('draft');
  await page.locator('#state-x').fill('');
  await button(page,'Apply changes').click();
  await expect(page.locator('#state-x')).toBeFocused();
  await expect(page.locator('.inspector [role=alert]')).toBeVisible();
  await expect(page.locator('#state-name')).toHaveValue('draft');
  await page.locator('#state-x').fill('135');
  await button(page,'Apply changes').click();
  await expect(page.locator('.graph-node text')).toHaveText('draft');
  await expect(page.locator('.inspector [role=alert]')).toHaveCount(0);
});

test('long labels fit inside a state without truncating saved data', async({page})=>{
  await page.goto('/');
  await page.locator('.machine-card').first().click();
  await page.locator('.empty-canvas button').click();
  const name='Estado_de_aceptación';
  await page.locator('#state-name').fill(name);
  await button(page,'Apply changes').click();
  const label=page.locator('.graph-node text');
  await expect(label).toHaveAttribute('aria-label',name);
  expect((await label.boundingBox()).width).toBeLessThan(44);
  const pending=page.waitForEvent('download');
  await button(page,'Save').click();
  const xml=await readFile(await (await pending).path(),'utf8');
  expect(xml).toContain(name);
});
