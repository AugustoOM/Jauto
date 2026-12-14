import { test, expect } from '@playwright/test';

const canvas = page => page.locator('#automaton-canvas');
const nodes = page => page.locator('[data-state-id]');
const links = page => page.locator('[data-edge-id]');
const button = (page,name) => page.getByRole('button',{name,exact:true});
test.beforeEach(async({page})=>{
  await page.goto('/');
  await page.getByRole('button',{name:/Finite automaton/}).click();
  await canvas(page).click({button:'right',position:{x:160,y:180}});
  await expect(nodes(page)).toHaveCount(1);
});

test('wheel pans in both axes and Ctrl+wheel keeps a fixed pointer anchor',async({page})=>{
  const node=nodes(page).first().locator('circle').first();
  const center=async()=>{const b=await node.boundingBox();return [b.x+b.width/2,b.y+b.height/2]};
  const [x,y]=await center();
  await page.mouse.move(x,y);
  await page.mouse.wheel(24,36);
  await expect.poll(center).toEqual([x-24,y-36]);
  await page.mouse.move(x-24,y-36);
  await page.keyboard.down('Control');
  await page.mouse.wheel(0,-100);
  await page.keyboard.up('Control');
  await expect(page.locator('.viewport-tools span')).not.toHaveText('100%');
  const [zx,zy]=await center();
  expect(Math.hypot(zx-x+24,zy-y+36)).toBeLessThan(1);
});

test('transition needs deliberate source and destination, including self-loops',async({page})=>{
  const position={x:160,y:180};
  await canvas(page).click({position,modifiers:['Shift']});
  await canvas(page).click({position,button:'right'});
  await expect(nodes(page)).toHaveCount(1);
  await expect(links(page)).toHaveCount(0);
  await button(page,'Add transition').click();
  await canvas(page).click({position});
  await expect(page.locator('.link-origin')).toHaveCount(1);
  await button(page,'Cancel').click();
  await expect(links(page)).toHaveCount(0);
  await canvas(page).click({position});
  await canvas(page).click({position});
  await expect(links(page)).toHaveCount(1);
  await button(page,'Undo').click();
  await expect(links(page)).toHaveCount(0);
});

test('escape, blur and lost capture discard previews without changing history',async({page})=>{
  const b=await canvas(page).boundingBox();
  for(const how of ['Escape','blur','lostpointercapture']){
    await page.mouse.move(b.x+160,b.y+180);
    await page.mouse.down();
    await page.mouse.move(b.x+210,b.y+220);
    await expect(nodes(page)).toHaveAttribute('transform','translate(210 220)');
    if(how==='Escape') await page.keyboard.press('Escape');
    else if(how==='blur') await page.evaluate(()=>window.dispatchEvent(new Event('blur')));
    else await canvas(page).dispatchEvent(how,{pointerId:1,pointerType:'mouse'});
    await expect(nodes(page)).toHaveAttribute('transform','translate(160 180)');
    await page.mouse.up();
  }
  await button(page,'Undo').click();
  await expect(nodes(page)).toHaveCount(0);
});

test('touch pinch replaces pending creation and two taps connect states',async({page})=>{
  const b=await canvas(page).boundingBox();
  const touch=(type,id,x,y)=>canvas(page).dispatchEvent('pointer'+type,{
    pointerType:'touch',pointerId:id,button:0,clientX:b.x+x,clientY:b.y+y,bubbles:true,
  });
  await button(page,'Add state').click();
  await touch('down',2,360,180);await touch('up',2,360,180);
  await expect(nodes(page)).toHaveCount(2);
  await button(page,'Add transition').click();
  await touch('down',3,160,180);await touch('up',3,160,180);
  await touch('down',4,360,180);await touch('up',4,360,180);
  await expect(links(page)).toHaveCount(1);
  await button(page,'Add state').click();
  await touch('down',5,100,80);await touch('down',6,200,80);
  await touch('move',6,300,80);await touch('up',6,300,80);await touch('up',5,100,80);
  await expect(page.locator('.viewport-tools span')).toHaveText('200%');
  await expect(nodes(page)).toHaveCount(2);
});
