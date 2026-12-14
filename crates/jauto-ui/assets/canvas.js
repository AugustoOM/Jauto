// Capture synchronously, even when the desktop event must travel through IPC.
const svg = document.getElementById('automaton-canvas');
const abort = new AbortController();
const {signal} = abort;
const resize = new ResizeObserver(([entry]) => {
    const {width,height} = entry.contentRect;
    dioxus.send({type:'size',width,height});
});
resize.observe(svg);
// Dioxus 0.7 wheel events only expose the delta. Include the SVG-local anchor.
svg.addEventListener('wheel', e => {
    e.preventDefault();
    const rect = svg.getBoundingClientRect();
    const unit = e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? rect.height : 1;
    dioxus.send({type:'wheel',x:e.clientX-rect.left,y:e.clientY-rect.top,
        dx:e.deltaX*unit,dy:e.deltaY*unit,zoom:e.ctrlKey});
}, {passive:false,signal});
svg.addEventListener('pointerdown', e => {
    if (e.isTrusted) svg.setPointerCapture(e.pointerId);
    if (e.button === 1) e.preventDefault();
}, {signal});
svg.addEventListener('contextmenu',e => e.preventDefault(),{signal});
window.addEventListener('blur',()=>dioxus.send({type:'cancel'}),{signal});
window.addEventListener('keydown', e => {
    if (e.isComposing || document.querySelector('dialog[open]')) return;
    if (e.key === 'Escape') dioxus.send({type:'cancel'});
    if (e.code === 'Space' && !e.target.closest('input,textarea,select,button,summary,[contenteditable=true]')) {
        e.preventDefault();
        if (!e.repeat) dioxus.send({type:'space',held:true});
    }
}, {signal});
window.addEventListener('keyup',e => {
    if (e.code === 'Space') dioxus.send({type:'space',held:false});
},{signal});
await dioxus.recv();
abort.abort();
resize.disconnect();
