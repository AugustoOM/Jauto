import {test,expect} from '@playwright/test';

test('original benchmark graph remains editable when the complete diagram is fitted',async({page},testInfo)=>{
  test.setTimeout(60000);await page.setViewportSize({width:1280,height:900});await page.goto('/');
  const states=Array.from({length:500},(_,i)=>`<state id="${i}" name="q${i}"><x>${(i%25)*100}</x><y>${Math.floor(i/25)*100}</y>${i===0?'<initial/>':''}${i===499?'<final/>':''}</state>`).join('');
  const transitions=Array.from({length:4000},(_,i)=>`<transition><from>${i%500}</from><to>${(i*17+1)%500}</to><read>${i%2}</read></transition>`).join('');
  const picker=page.waitForEvent('filechooser');await page.getByRole('button',{name:'Open',exact:true}).click();await (await picker).setFiles({name:'original-benchmark.jff',mimeType:'application/xml',buffer:Buffer.from(`<structure><type>fa</type><automaton>${states}${transitions}</automaton></structure>`)});
  await page.getByRole('button',{name:'Fit diagram',exact:true}).click();await expect(page.locator('[data-state-id]')).toHaveCount(500);await expect(page.locator('[data-edge-id]')).toHaveCount(4000);
  const node=page.locator('[data-state-id="26"]'),circle=await node.locator('circle').first().boundingBox(),start={x:circle.x+circle.width/2,y:circle.y+circle.height/2};
  await page.mouse.move(start.x,start.y);await page.mouse.down();
  const frames=await page.evaluate(async(start)=>{const canvas=document.getElementById('automaton-canvas'),gaps=[];let previous=performance.now();for(let i=1;i<=60;i++){canvas.dispatchEvent(new PointerEvent('pointermove',{pointerId:1,pointerType:'mouse',buttons:1,bubbles:true,clientX:start.x+i/2,clientY:start.y+i/4}));await new Promise(requestAnimationFrame);const now=performance.now();gaps.push(now-previous);previous=now;}return gaps.slice(3);},start);
  await expect(node).not.toHaveAttribute('transform','translate(100 100)');await page.mouse.move(start.x+30,start.y+15);await page.mouse.up();await page.getByRole('button',{name:'Undo',exact:true}).click();await expect(node).toHaveAttribute('transform','translate(100 100)');
  frames.sort((a,b)=>a-b);const result={states:500,transitions:4000,fixture:'original TypeScript benchmark, fitted diagram',frameMedianMs:frames[Math.floor(frames.length/2)],frameP95Ms:frames[Math.floor(frames.length*.95)],frameMaxMs:frames.at(-1)};console.log('UI_FITTED_BENCHMARK '+JSON.stringify(result));await testInfo.attach('ui-fitted-benchmark.json',{body:Buffer.from(JSON.stringify(result,null,2)),contentType:'application/json'});
});

test('500 states and 4000 transitions remain editable with viewport culling',async({page},testInfo)=>{
  test.setTimeout(60000);await page.setViewportSize({width:1280,height:900});await page.goto('/');
  const states=Array.from({length:500},(_,i)=>`<state id="${i}" name="q${i}"><x>${160+(i%25)*140}</x><y>${180+Math.floor(i/25)*140}</y>${i===0?'<initial/>':''}${i===499?'<final/>':''}</state>`).join('');
  const transitions=Array.from({length:4000},(_,i)=>`<transition><from>${Math.floor(i/8)}</from><to>${(Math.floor(i/8)+i%8+1)%500}</to><read>${i%8}</read></transition>`).join('');
  const file=page.waitForEvent('filechooser');await page.getByRole('button',{name:'Open',exact:true}).click();
  const started=Date.now();await (await file).setFiles({name:'benchmark.jff',mimeType:'application/xml',buffer:Buffer.from(`<structure><type>fa</type><automaton>${states}${transitions}</automaton></structure>`)});
  await expect(page.getByText('500 states · 4000 transitions',{exact:true})).toBeVisible();const importMs=Date.now()-started;
  const visibleStates=await page.locator('[data-state-id]').count();const visibleEdges=await page.locator('[data-edge-id]').count();expect(visibleStates).toBeLessThan(100);expect(visibleEdges).toBeLessThan(4000);
  const canvas=await page.locator('#automaton-canvas').boundingBox();await page.mouse.move(canvas.x+160,canvas.y+180);await page.mouse.down();
  const frames=await page.evaluate(async({x,y})=>{
    const canvas=document.getElementById('automaton-canvas'),gaps=[];let previous=performance.now();
    for(let i=1;i<=60;i++){
      canvas.dispatchEvent(new PointerEvent('pointermove',{pointerId:1,pointerType:'mouse',buttons:1,bubbles:true,clientX:x+160+i,clientY:y+180+i/2}));
      await new Promise(requestAnimationFrame);const now=performance.now();gaps.push(now-previous);previous=now;
    }return gaps.slice(3);
  },canvas);
  await expect(page.locator('[data-state-id="0"]')).toHaveAttribute('transform','translate(220 210)');
  await page.mouse.move(canvas.x+220,canvas.y+210);await page.mouse.up();
  await expect(page.getByLabel('X',{exact:true})).toHaveValue('220');await page.getByRole('button',{name:'Undo',exact:true}).click();await expect(page.getByLabel('X',{exact:true})).toHaveValue('160');
  frames.sort((a,b)=>a-b);const result={states:500,transitions:4000,importMs,visibleStates,visibleEdges,dragFrames:frames.length,frameMedianMs:frames[Math.floor(frames.length/2)],frameP95Ms:frames[Math.floor(frames.length*.95)],frameMaxMs:frames.at(-1)};
  console.log('UI_BENCHMARK '+JSON.stringify(result));await testInfo.attach('ui-benchmark.json',{body:Buffer.from(JSON.stringify(result,null,2)),contentType:'application/json'});
});
