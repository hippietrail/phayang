let wasm, stepLimit = 0, activeSteps = new Array(), shownRules = 0, audioCtx;
const CONTOURS = {
  "High": new Array(240, 240), "Mid": new Array(200, 200), "Low": new Array(175, 145),
  "Rising": new Array(170, 260), "Low-Rising": new Array(155, 215), "High-Falling": new Array(280, 190)
};
const LEGENDS = {
  "mode-tone": new Array(
    new Array("t-high","High ˦","High"), new Array("t-mid","Mid ˧","Mid"), new Array("t-low","Low ˨˩","Low"),
    new Array("t-rise","Rising ˨˦","Rising"), new Array("t-lowrise","Low-Rise ˩˧","Low-Rising"), new Array("t-fall","High-Fall ˥˧","High-Falling")
  ),
  "mode-class": new Array(new Array("c-high","High Class (ສູງ)"), new Array("c-mid","Mid Class (ກາງ)"), new Array("c-low","Low Class (ຕ່ຳ)")),
  "mode-ld": new Array(new Array("ld-live","Live (ຄຳເປັນ)"), new Array("ld-dead","Dead (ຄຳຕາຍ)")),
  "mode-len": new Array(new Array("len-long","Long Vowel"), new Array("len-short","Short Vowel"))
};

function getAudioCfg() {
  return {
    shift: parseFloat(document.getElementById('sldPitch').value),
    dur: parseFloat(document.getElementById('sldDur').value),
    gap: parseFloat(document.getElementById('sldGap').value)
  };
}

function playTone(name, durOverride = null, delay = 0) {
  if (!document.getElementById('chkAudio').checked || !CONTOURS[name]) return;
  audioCtx = audioCtx || new (window.AudioContext || window.webkitAudioContext)();
  const cfg = getAudioCfg(), dur = durOverride || cfg.dur;
  const pair = CONTOURS[name], t0 = audioCtx.currentTime + delay;
  const osc = audioCtx.createOscillator(), gain = audioCtx.createGain();
  osc.type = 'triangle';
  osc.frequency.setValueAtTime(Math.max(80, pair.at(0) + cfg.shift), t0);
  osc.frequency.exponentialRampToValueAtTime(Math.max(80, pair.at(1) + cfg.shift), t0 + dur * 0.92);
  gain.gain.setValueAtTime(0.001, t0);
  gain.gain.exponentialRampToValueAtTime(0.28, t0 + 0.04);
  gain.gain.setValueAtTime(0.26, t0 + dur * 0.72);
  gain.gain.exponentialRampToValueAtTime(0.001, t0 + dur);
  osc.connect(gain); gain.connect(audioCtx.destination);
  osc.start(t0); osc.stop(t0 + dur + 0.02);
}

function playMelody() {
  const cfg = getAudioCfg(), step = cfg.dur * 0.76;
  const nodes = Array.from(document.querySelectorAll('#out .stream > *'));
  let t = 0;
  nodes.forEach(el => {
    const tok = el.classList.contains('tok') ? el : el.querySelector('.tok');
    if (tok) {
      playTone(tok.dataset.tone, cfg.dur, t);
      const startMs = t * 1000;
      setTimeout(() => { tok.style.outline = '2px solid #fff'; }, startMs);
      setTimeout(() => { tok.style.outline = ''; }, startMs + cfg.dur * 900);
      t += step;
    } else if (el.classList.contains('nonlao') || el.classList.contains('broken')) {
      t += step * (cfg.gap - 1.0);
    }
  });
}

function renderLegend() {
  const mode = document.getElementById('colorMode').value;
  document.getElementById('legend').innerHTML = LEGENDS[mode].map(it =>
    `<span class="swatch ${it.at(0)}" data-tone="${it.at(2) || ''}">${it.at(1)}${it.at(2) ? ' 🔊' : ''}</span>`
  ).join('');
}

function initFonts() {
  const candidates = new Array("Noto Sans Lao", "Phetsarath OT", "Saysettha OT", "Lao MN", "Lao Sangam MN", "Noto Serif Lao", "DokChampa", "Leelawadee UI", "sans-serif");
  const sel = document.getElementById('fontSel');
  sel.innerHTML = '';
  candidates.filter(f => f === "sans-serif" || document.fonts.check(`24px "${f}"`)).forEach(f => {
    const opt = document.createElement('option'); opt.value = f; opt.textContent = `Font: ${f}`; sel.appendChild(opt);
  });
  sel.onchange = () => { document.querySelectorAll('.stream, textarea').forEach(el => el.style.fontFamily = `"${sel.value}", sans-serif`); };
}

function runParse() {
  if (!wasm) return;
  const text = document.getElementById('src').value;
  const strict = parseInt(document.getElementById('strictMode').value, 10);
  const enc = new TextEncoder().encode(text);
  const ptr = wasm.alloc(enc.length);
  new Uint8Array(wasm.memory.buffer, ptr, enc.length).set(enc);
  const outLen = wasm.parse_html(ptr, enc.length, stepLimit, strict);
  document.getElementById('out').innerHTML = new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, wasm.out_ptr(), outLen));
}

function renderRules() {
  document.getElementById('ruleList').innerHTML = activeSteps.slice(0, shownRules).map(s => {
    const parts = s.split('|');
    return `<div class="step-row"><b>${parts.at(0)}</b>: ${parts.at(1)} → <b>[${parts.at(2)}]</b></div>`;
  }).join('');
}

document.getElementById('out').addEventListener('click', e => {
  const tok = e.target.closest('.tok');
  if (!tok) return;
  playTone(tok.dataset.tone, getAudioCfg().dur * 1.4, 0);
  activeSteps = tok.dataset.steps.split(';;');
  shownRules = 1;
  renderRules();
});
document.getElementById('legend').addEventListener('click', e => {
  const sw = e.target.closest('.swatch');
  if (sw && sw.dataset.tone) playTone(sw.dataset.tone, getAudioCfg().dur * 1.4, 0);
});
document.getElementById('sldPitch').oninput = e => { document.getElementById('lblPitch').textContent = e.target.value; };
document.getElementById('sldDur').oninput = e => { document.getElementById('lblDur').textContent = parseFloat(e.target.value).toFixed(2); };
document.getElementById('sldGap').oninput = e => { document.getElementById('lblGap').textContent = parseFloat(e.target.value).toFixed(1); };
document.getElementById('colorMode').onchange = e => { document.body.className = e.target.value; renderLegend(); };
document.getElementById('strictMode').onchange = () => runParse();
document.getElementById('btnAll').onclick = () => { stepLimit = 0; runParse(); };
document.getElementById('btnMelody').onclick = () => playMelody();
document.getElementById('btnStep0').onclick = () => { stepLimit = 1; runParse(); };
document.getElementById('btnNext').onclick = () => { stepLimit = (stepLimit === 0 ? 1 : stepLimit + 1); runParse(); };
document.getElementById('btnPrev').onclick = () => { if (stepLimit > 1) { stepLimit--; runParse(); } };
document.getElementById('btnRuleStep').onclick = () => { if (shownRules < activeSteps.length) { shownRules++; renderRules(); } };
document.getElementById('btnRuleAll').onclick = () => { shownRules = activeSteps.length; renderRules(); };
document.getElementById('src').addEventListener('input', () => { stepLimit = 0; runParse(); });

renderLegend();
(async () => {
  await document.fonts.ready;
  initFonts();
  const bin = Uint8Array.from(atob(window.WASM_B64), c => c.charCodeAt(0));
  const { instance } = await WebAssembly.instantiate(bin);
  wasm = instance.exports;
  runParse();
})();
