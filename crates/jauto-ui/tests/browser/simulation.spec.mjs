import { test,expect } from '@playwright/test';
import { readFile } from 'node:fs/promises';
const xml='<structure><type>fa</type><automaton><state id="0" name="q0"><x>160</x><y>180</y><initial/><final/></state><transition><from>0</from><to>0</to><read>a</read></transition></automaton></structure>';
async function open(page,content,name='machine.jff'){await page.goto('/');const choice=page.waitForEvent('filechooser');await page.getByRole('button',{name:'Open',exact:true}).click();await (await choice).setFiles({name,mimeType:'application/xml',buffer:Buffer.from(content)});await expect(page.getByText(name,{exact:true})).toBeVisible();}
test('executes and replays a complete witness without advancing the execution head',async({page})=>{
  await open(page,xml);await page.getByLabel('Input string').fill('aa');await page.getByRole('button',{name:'Reset',exact:true}).click();await expect(page.locator('.status-badge')).toHaveText('running');await page.getByRole('button',{name:'Next step'}).click();await page.getByRole('button',{name:'Next step'}).click();await expect(page.locator('.status-badge')).toHaveText('accepted');await expect(page.locator('.accepting-path')).toContainText('jff_fa_t0 → jff_fa_t0');await page.getByRole('button',{name:'Previous',exact:true}).click();await expect(page.locator('.status-badge')).toHaveText('running');await page.getByRole('button',{name:'Next step'}).click();await expect(page.getByText('Frame 2 / 2',{exact:true})).toBeVisible();
});
test('plays and pauses with a single timer, and semantic edits invalidate the trace',async({page})=>{
  await open(page,xml);await page.getByLabel('Input string').fill('a'.repeat(20));await page.getByLabel('Playback speed').selectOption('100');await page.getByRole('button',{name:'Play',exact:true}).click();await expect(page.locator('.graph-edge.executed')).toHaveCount(1);await page.getByRole('button',{name:'Pause',exact:true}).click();const frame=await page.getByText(/^Frame \d/).textContent();await page.waitForTimeout(180);await expect(page.getByText(frame,{exact:true})).toBeVisible();
  await page.locator('[data-state-id="0"]').click();await page.getByLabel('Final state',{exact:true}).uncheck();await page.getByRole('button',{name:'Apply changes'}).click();await expect(page.getByText('The machine changed. Restart the simulation.',{exact:true})).toBeVisible();
});
test('runs native batch outcomes including epsilon and rejection',async({page})=>{
  await open(page,xml);await page.getByRole('tab',{name:'Batch testing'}).click();await page.getByLabel('Batch inputs').fill('aa\n\nb');await page.getByRole('button',{name:'Run batch',exact:true}).click();const rows=page.locator('.batch-results tbody tr');await expect(rows).toHaveCount(3);await expect(rows.nth(0)).toContainText('accepted');await expect(rows.nth(1)).toContainText('ε');await expect(rows.nth(1)).toContainText('accepted');await expect(rows.nth(2)).toContainText('rejected');
});
test('shows PDA stack and all three Turing tapes from vendor fixtures',async({page})=>{
  const root=new URL('../../../jauto-jff/tests/fixtures/official/',import.meta.url);
  await open(page,await readFile(new URL('pdaexample.jff',root),'utf8'));await page.getByLabel('Input string').fill('ab');await page.getByRole('button',{name:'Reset',exact:true}).click();await expect(page.getByLabel('Stack',{exact:true})).toContainText('Z');
  await page.getByRole('button',{name:/Jauto home/}).click();const choice=page.waitForEvent('filechooser');await page.getByRole('button',{name:'Open',exact:true}).click();await (await choice).setFiles(new URL('turingAnBnCnMulti.jff',root).pathname.replace(/^\/([A-Za-z]:)/,'$1'));await page.getByLabel('Input string').fill('abc');await page.getByRole('button',{name:'Reset',exact:true}).click();await expect(page.locator('.tape-view')).toHaveCount(3);await expect(page.locator('.tape-cell.head')).toHaveCount(3);
});
test('converts regex to NFA, determinizes and restores the old graph with undo',async({page})=>{
  await page.goto('/');await page.getByRole('button',{name:/Finite automaton/}).click();await page.getByRole('button',{name:'Conversions',exact:true}).click();await page.getByLabel('Regular expression',{exact:true}).fill('a*');await page.getByRole('button',{name:'Regex → NFA',exact:true}).click();await expect(page.locator('[data-state-id]')).not.toHaveCount(0);await page.getByRole('button',{name:'Conversions',exact:true}).click();await page.getByRole('button',{name:'NFA → DFA',exact:true}).click();await page.getByLabel('Input string').fill('aaa');await page.getByRole('button',{name:'Play',exact:true}).click();await expect(page.locator('.status-badge')).toHaveText('accepted');await page.getByRole('button',{name:'Undo',exact:true}).click();await expect(page.getByText(/The machine changed/)).toBeVisible();
});


test('simulation retains trace, selection and inputs when folded or localized',async({page})=>{
  await page.emulateMedia({reducedMotion:'reduce'});
  await open(page,xml);
  await page.locator('.graph-node').click();
  await page.getByLabel('Input string').fill('a');
  await page.getByRole('button',{name:'Reset',exact:true}).click();
  await page.getByRole('button',{name:'Next step'}).click();
  await expect(page.locator('.graph-node.selected.active')).toHaveCount(1);
  await expect(page.locator('.graph-edge.executed path')).toHaveCSS('animation-name','none');
  await page.getByRole('button',{name:'Simulation',exact:true}).click();
  await expect(page.locator('#sim-body')).toBeHidden();
  await page.getByLabel('Language').selectOption('es');
  await page.getByRole('button',{name:'Tema claro'}).click();
  await expect(page.locator('.status-badge')).toHaveText('aceptada');
  await page.getByRole('button',{name:'Simulación',exact:true}).click();
  await expect(page.getByLabel('Cadena de entrada')).toHaveValue('a');
  await expect(page.getByText('Paso 1 / 1')).toBeVisible();
  await page.getByRole('button',{name:'Anterior',exact:true}).click();
  await expect(page.locator('.status-badge')).toHaveText('en curso');
  await page.getByRole('tab',{name:'Individual'}).press('ArrowRight');
  await page.getByLabel('Entradas del lote').fill('a\nb');
  await page.getByRole('button',{name:'Ejecutar lote'}).click();
  await expect(page.locator('tbody tr td:nth-child(2)')).toHaveText(['aceptada','rechazada']);
});
